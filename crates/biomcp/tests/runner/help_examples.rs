//! Execute the published argument arrays, using the originating case as replay evidence.
use super::{case_data, launch, run_loaded_case, schema};
use libtest_mimic::Trial;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn trial() -> Trial {
    Trial::test("schema-discovery/help-examples", || {
        check().map_err(Into::into)
    })
    .with_ignored_flag(true)
}

fn check() -> Result<(), String> {
    let catalog = std::fs::read(launch::checkout().join("../../site/src/data/help.json"))
        .map_err(|error| error.to_string())?;
    let catalog: Value = serde_json::from_slice(&catalog).map_err(|error| error.to_string())?;
    let paths: Vec<(String, usize)> = serde_json::from_str(include_str!(concat!(
        env!("OUT_DIR"),
        "/example-cases.json"
    )))
    .map_err(|error| error.to_string())?;
    let mut replays = BTreeMap::new();
    for (file, index) in paths {
        let path = launch::fixtures().join("cases").join(file);
        let case = case_data::read_case(&path)?;
        let args = case
            .steps
            .get(index)
            .ok_or("example step index is out of range")?
            .run
            .clone()
            .ok_or("example has no CLI call")?;
        replays.entry(args).or_insert((path, index));
    }
    let mut examples = arguments(&catalog)?;
    let env = launch::Environment::new().map_err(|error| error.to_string())?;
    let saved = run(&env, &["help".into(), "saved".into()])?;
    examples.extend(arguments(
        saved.get("result").ok_or("saved help has no result")?,
    )?);
    if examples.is_empty() {
        return Err("the help catalog contains no runnable examples".into());
    }
    let registry = schema::Registry::embedded()?;
    let mut failures = Vec::new();
    for example in examples {
        let result = match replays.get(&example) {
            Some((path, index)) => replay(path, *index, &registry),
            None => direct(&example),
        };
        match result {
            Ok(reply) if reply.get("status").and_then(Value::as_str) != Some("absent") => {}
            Ok(_) => failures.push(format!("biomcp {} returned absent", example.join(" "))),
            Err(error) => failures.push(format!("biomcp {}: {error}", example.join(" "))),
        }
    }
    if failures.is_empty() {
        Ok(())
    } else {
        Err(failures.join("\n"))
    }
}

fn arguments(help: &Value) -> Result<BTreeSet<Vec<String>>, String> {
    let mut examples = BTreeSet::new();
    let commands = help
        .get("commands")
        .and_then(Value::as_array)
        .ok_or("missing help commands")?;
    for command in commands {
        if let Some(calls) = command.get("examples").and_then(Value::as_array) {
            for call in calls {
                examples.insert(serde_json::from_value(call.clone()).map_err(|e| e.to_string())?);
            }
        }
    }
    Ok(examples)
}

fn replay(
    path: &std::path::Path,
    step: usize,
    registry: &schema::Registry,
) -> Result<Value, String> {
    let mut case = case_data::read_case(path)?;
    let example = case
        .steps
        .get(step)
        .ok_or("example step index is out of range")?;
    if example.exit != 0 {
        return Err("its replay expects a nonzero exit".into());
    }
    case.steps.truncate(step + 1);
    run_loaded_case(case, path, registry, None)
}

fn direct(args: &[String]) -> Result<Value, String> {
    let env = launch::Environment::new().map_err(|error| error.to_string())?;
    if args.starts_with(&["get".into(), "diagnostic".into()])
        && args.windows(2).any(|pair| pair == ["--source", "who-ivd"])
    {
        run(&env, &["sync".into(), "who-ivd".into()])?;
    }
    if args.first().is_some_and(|verb| verb == "saved") {
        let add = [
            "saved",
            "list",
            "add",
            "braf-genes",
            "--entity",
            "gene",
            "BRAF",
        ]
        .map(String::from);
        run(&env, &add)?;
    }
    run(&env, args)
}

fn run(env: &launch::Environment, args: &[String]) -> Result<Value, String> {
    let output = env
        .command(env!("CARGO_BIN_EXE_biomcp"), args)
        .output()
        .map_err(|error| error.to_string())?;
    if !output.status.success() {
        return Err(format!(
            "{}: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    Ok(serde_json::from_slice(&output.stdout).unwrap_or(Value::Null))
}
