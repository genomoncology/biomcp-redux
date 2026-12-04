//! Run every published help example live, page by page, from a clean store.
//!
//! Each command page's examples run in order in a fresh home with no keys and no store, so an
//! example passes only with the setup that the page itself shows before it, such as
//! `saved list add` before `saved delete` or `sync gtr` before a GTR search.
use super::launch;
use libtest_mimic::Trial;
use serde_json::Value;

/// Pages run side by side; this bounds how many publishers see the gate at once.
const PARALLEL_PAGES: usize = 4;
/// A command page and its examples, in the order the page shows them.
type Page = (String, Vec<Vec<String>>);
/// Keyless publisher rate limits reset within seconds; wait this long before a retry.
const RETRY_PAUSE: std::time::Duration = std::time::Duration::from_secs(20);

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
        Err(Failure::NotRun(reason)) => return Err(format!("saved help was refused: {reason}")),
        Err(Failure::Other(error)) => return Err(error),
    };
    pages.extend(pages_of(
        saved.get("result").ok_or("saved help has no result")?,
    )?);
    pages.retain(|(_, examples)| !examples.is_empty());
    if pages.is_empty() {
        return Err("the help catalog contains no runnable examples".into());
    }
    // Deal the pages round-robin to a fixed set of workers; each returns its own findings.
    let (failures, keyed) = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..PARALLEL_PAGES)
            .map(|worker| {
                let share: Vec<&Page> = pages.iter().skip(worker).step_by(PARALLEL_PAGES).collect();
                scope.spawn(move || {
                    let mut failed = Vec::new();
                    let mut skipped = Vec::new();
                    for (page, examples) in share {
                        let (f, k) = run_page(page, examples);
                        failed.extend(f);
                        skipped.extend(k);
                    }
                    (failed, skipped)
                })
            })
            .collect();
        let mut failures = Vec::new();
        let mut keyed = Vec::new();
        for worker in workers {
            match worker.join() {
                Ok((f, k)) => {
                    failures.extend(f);
                    keyed.extend(k);
                }
                Err(_) => failures.push("a help-example worker stopped".to_owned()),
            }
        }
        (failures, keyed)
    });
    if !keyed.is_empty() {
        use std::io::Write as _;
        let _ = writeln!(
            std::io::stdout().lock(),
            "help examples a source refused for want of a key, rate limit or time, not checked:\n{}",
            keyed.join("\n")
        );
    }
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
        // Two retries absorb a publisher's passing outage, slowness or keyless rate limit.
        let mut outcome = run(&env, example);
        for _ in 0..2 {
            match &outcome {
                Err(Failure::Other(_)) => {}
                Err(Failure::NotRun(reason)) if reason != "no-key" => {}
                _ => break,
            }
            std::thread::sleep(RETRY_PAUSE);
            outcome = run(&env, example);
        }
        match outcome {
            Ok(reply) if reply.get("status").and_then(Value::as_str) == Some("absent") => {
                failures.push(format!("{shown} returned absent"));
            }
            Ok(_) => {}
            Err(Failure::NotRun(reason)) => keyed.push(format!("{shown} ({reason})")),
            Err(Failure::Other(error)) => failures.push(format!("{shown}: {error}")),
        }
    }
    (failures, keyed)
}

fn pages_of(help: &Value) -> Result<Vec<Page>, String> {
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
    /// Every failing source refused for want of a key, a keyless rate limit or time.
    NotRun(String),
    Other(String),
}

fn run(env: &launch::Environment, args: &[String]) -> Result<Value, Failure> {
    let output = env
        .command(env!("CARGO_BIN_EXE_biomcp"), args)
        .output()
        .map_err(|error| Failure::Other(error.to_string()))?;
    let reply: Value = serde_json::from_slice(&output.stdout).unwrap_or(Value::Null);
    if !output.status.success() {
        if let Some(reason) = refusal(&reply) {
            return Err(Failure::NotRun(reason));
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

/// The one reason every failing source gave, when it is a missing key, a keyless rate limit or
/// a publisher that did not answer in time: conditions of the gate run, not of the example.
fn refusal(reply: &Value) -> Option<String> {
    let mut reasons = Vec::new();
    collect_reasons(reply, &mut reasons);
    let first = reasons.first()?.clone();
    (["no-key", "rate-limited", "deadline-exceeded"].contains(&first.as_str())
        && reasons.iter().all(|reason| *reason == first))
    .then_some(first)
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
