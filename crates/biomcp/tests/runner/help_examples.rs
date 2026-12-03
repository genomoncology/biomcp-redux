//! Execute the published argument arrays, using the originating case as replay evidence.
use super::{case_data, launch, run_loaded_case, schema};
use libtest_mimic::Trial;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn trial() -> Trial {
    Trial::test("help-examples/published-commands", || {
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
        let args = case.steps[index]
            .run
            .clone()
            .ok_or("example has no CLI call")?;
        replays.entry(args).or_insert((path, index));
    }
    let mut examples = arguments(&catalog)?;
    let env = launch::Environment::new().map_err(|error| error.to_string())?;
    let saved = run(&env, &["help".into(), "saved".into()])?;
    examples.extend(arguments(&saved["result"])?);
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
            Ok(reply) if reply["status"] != "absent" => {}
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
    for command in help["commands"].as_array().ok_or("missing help commands")? {
        if let Some(calls) = command["examples"].as_array() {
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
    if case.steps[step].exit != 0 {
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
    if args.starts_with(&["saved".into(), "changed".into()])
        || args.iter().any(|word| word == "--save-as")
    {
        let fixture = launch::fixtures().join("replies/trial/condition");
        let globals = env.globals(Some(&fixture), false);
        if args[0] == "saved" {
            let setup = [
                "search",
                "trial",
                "--condition",
                "melanoma",
                "--save-as",
                "melanoma-trials",
            ];
            let call: Vec<_> = globals
                .iter()
                .cloned()
                .chain(setup.map(String::from))
                .collect();
            run(&env, &call)?;
        }
        let call: Vec<_> = globals.into_iter().chain(args.iter().cloned()).collect();
        return run(&env, &call);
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
