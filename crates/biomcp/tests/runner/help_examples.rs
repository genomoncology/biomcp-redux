//! Run every published help example live, page by page, from a clean store.
//!
//! Each command page's examples run in order in a fresh home with no keys and no store, so an
//! example passes only with the setup that the page itself shows before it, such as
//! `saved list add` before `saved delete` or `sync gtr` before a GTR search.
use super::launch;
use libtest_mimic::Trial;
use serde_json::Value;
use std::sync::Mutex;

/// Pages run side by side; this bounds how many publishers see the gate at once.
const PARALLEL_PAGES: usize = 4;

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
    let mut pages = pages_of(&catalog)?;
    let env = launch::Environment::new().map_err(|error| error.to_string())?;
    let saved = match run(&env, &["help".into(), "saved".into()]) {
        Ok(saved) => saved,
        Err(Failure::NeedsKey) => return Err("saved help asked for a key".into()),
        Err(Failure::Other(error)) => return Err(error),
    };
    pages.extend(pages_of(
        saved.get("result").ok_or("saved help has no result")?,
    )?);
    pages.retain(|(_, examples)| !examples.is_empty());
    if pages.is_empty() {
        return Err("the help catalog contains no runnable examples".into());
    }
    let queue = Mutex::new(pages.into_iter());
    let failures = Mutex::new(Vec::new());
    let keyed = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..PARALLEL_PAGES {
            scope.spawn(|| {
                loop {
                    let next = queue.lock().map(|mut queue| queue.next()).ok().flatten();
                    let Some((page, examples)) = next else { break };
                    let (failed, skipped) = run_page(&page, &examples);
                    if let Ok(mut all) = failures.lock() {
                        all.extend(failed);
                    }
                    if let Ok(mut all) = keyed.lock() {
                        all.extend(skipped);
                    }
                }
            });
        }
    });
    let keyed = keyed.into_inner().map_err(|error| error.to_string())?;
    if !keyed.is_empty() {
        use std::io::Write as _;
        let _ = writeln!(
            std::io::stdout().lock(),
            "help examples that need a key, not run keyless:\n{}",
            keyed.join("\n")
        );
    }
    let failures = failures.into_inner().map_err(|error| error.to_string())?;
    if failures.is_empty() {
        Ok(())
    } else {
        Err(failures.join("\n"))
    }
}

/// Run one page's examples in order in a clean environment; return failures and key refusals.
fn run_page(page: &str, examples: &[Vec<String>]) -> (Vec<String>, Vec<String>) {
    let mut failures = Vec::new();
    let mut keyed = Vec::new();
    let env = match launch::Environment::new() {
        Ok(env) => env,
        Err(error) => return (vec![format!("{page}: {error}")], keyed),
    };
    for example in examples {
        let shown = format!("{page}: biomcp {}", example.join(" "));
        // One retry absorbs a publisher's passing rate limit or outage.
        let outcome = match run(&env, example) {
            Err(Failure::Other(_)) => {
                std::thread::sleep(std::time::Duration::from_secs(5));
                run(&env, example)
            }
            outcome => outcome,
        };
        match outcome {
            Ok(reply) if reply.get("status").and_then(Value::as_str) == Some("absent") => {
                failures.push(format!("{shown} returned absent"));
            }
            Ok(_) => {}
            Err(Failure::NeedsKey) => keyed.push(shown),
            Err(Failure::Other(error)) => failures.push(format!("{shown}: {error}")),
        }
    }
    (failures, keyed)
}

fn pages_of(help: &Value) -> Result<Vec<(String, Vec<Vec<String>>)>, String> {
    let commands = help
        .get("commands")
        .and_then(Value::as_array)
        .ok_or("missing help commands")?;
    commands
        .iter()
        .map(|command| {
            let name = command
                .get("command")
                .and_then(Value::as_array)
                .map(|words| {
                    words
                        .iter()
                        .filter_map(Value::as_str)
                        .collect::<Vec<_>>()
                        .join(" ")
                })
                .unwrap_or_default();
            let examples = match command.get("examples") {
                Some(calls) => serde_json::from_value(calls.clone()).map_err(|e| e.to_string())?,
                None => Vec::new(),
            };
            Ok((format!("help {name}"), examples))
        })
        .collect()
}

enum Failure {
    /// The source needs a key the gate does not hold.
    NeedsKey,
    Other(String),
}

fn run(env: &launch::Environment, args: &[String]) -> Result<Value, Failure> {
    let output = env
        .command(env!("CARGO_BIN_EXE_biomcp"), args)
        .output()
        .map_err(|error| Failure::Other(error.to_string()))?;
    let reply: Value = serde_json::from_slice(&output.stdout).unwrap_or(Value::Null);
    if !output.status.success() {
        if needs_key(&reply) {
            return Err(Failure::NeedsKey);
        }
        return Err(Failure::Other(format!(
            "{}: {}{}",
            output.status,
            String::from_utf8_lossy(&output.stdout)
                .chars()
                .take(600)
                .collect::<String>(),
            String::from_utf8_lossy(&output.stderr)
        )));
    }
    Ok(reply)
}

/// A reply whose only failing sources were refused for lack of a key.
fn needs_key(reply: &Value) -> bool {
    let mut reasons = Vec::new();
    collect_reasons(reply, &mut reasons);
    !reasons.is_empty() && reasons.iter().all(|reason| reason == "no-key")
}

fn collect_reasons(value: &Value, reasons: &mut Vec<String>) {
    match value {
        Value::Object(map) => {
            if let Some(Value::String(reason)) = map.get("reason") {
                reasons.push(reason.clone());
            }
            map.values()
                .for_each(|value| collect_reasons(value, reasons));
        }
        Value::Array(items) => items
            .iter()
            .for_each(|value| collect_reasons(value, reasons)),
        _ => {}
    }
}
