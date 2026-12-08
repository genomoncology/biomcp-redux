//! Run every published help example, page by page, from a clean store.
//!
//! Each command page's examples run in order in a fresh home with no keys and no store, so an
//! example passes only with the setup that the page itself shows before it, such as
//! `saved list add` before `saved delete` or `sync gtr` before a GTR search.
//!
//! By default the pages replay the saved replies in `tests/replies/help-examples`, so no source
//! outage can fail the docs check. `BIOMCP_HELP_EXAMPLES=live` runs them against the live sources
//! (the nightly live check), and `BIOMCP_HELP_EXAMPLES=record` runs them live and saves their
//! replies (`make help-examples-record`, which then trims the large bundles).
use super::launch;
use libtest_mimic::Trial;
use serde_json::Value;
use std::path::Path;

/// Pages run side by side; this bounds how many publishers see a live run at once.
const PARALLEL_PAGES: usize = 4;
/// A command page's words and its examples, in the order the page shows them.
type Page = (String, Vec<Vec<String>>);
/// Keyless publisher rate limits reset within seconds; wait this long before a retry.
const RETRY_PAUSE: std::time::Duration = std::time::Duration::from_secs(20);
const SAVED_REPLIES: &str = "replies/help-examples";
const REFRESH: &str = "make help-examples-record";
/// A recording downloads whole bundles, such as GTR's 176 MiB XML release, on a busy machine.
const RECORD_SECONDS: u64 = 1800;

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Replay,
    Live,
    Record,
}

pub(super) fn trial() -> Trial {
    Trial::test("schema-discovery/help-examples", || {
        check().map_err(Into::into)
    })
    .with_ignored_flag(true)
}

#[expect(
    clippy::disallowed_methods,
    reason = "The live and recording runs are selected only by an explicit job variable"
)]
fn mode() -> Result<Mode, String> {
    match std::env::var("BIOMCP_HELP_EXAMPLES").as_deref() {
        Err(std::env::VarError::NotPresent) | Ok("replay") => Ok(Mode::Replay),
        Ok("live") => Ok(Mode::Live),
        Ok("record") => Ok(Mode::Record),
        _ => Err("BIOMCP_HELP_EXAMPLES must be replay, live or record".into()),
    }
}

fn check() -> Result<(), String> {
    let mode = mode()?;
    let pages = pages()?;
    let (mut failures, keyed) = match mode {
        Mode::Record => record(&pages),
        Mode::Live => run_pages(&pages, |page, examples| {
            run_page(page, examples, Replies::Live)
        }),
        Mode::Replay => {
            let saved = launch::fixtures().join(SAVED_REPLIES);
            run_pages(&pages, |page, examples| {
                run_page(page, examples, Replies::Saved(&saved))
            })
        }
    };
    failures.sort();
    if !keyed.is_empty() {
        use std::io::Write as _;
        let _ = writeln!(
            std::io::stdout().lock(),
            "help examples a source refused for want of a key, rate limit or time, not checked:\n{}",
            keyed.join("\n")
        );
    }
    if mode == Mode::Live {
        // The nightly live check reports these lines, one per failed example.
        use std::io::Write as _;
        let mut out = std::io::stdout().lock();
        for failure in &failures {
            let _ = writeln!(
                out,
                "FAIL {}",
                failure.split_whitespace().collect::<Vec<_>>().join(" ")
            );
        }
    }
    if failures.is_empty() {
        Ok(())
    } else {
        Err(failures.join("\n"))
    }
}

/// Every help page with examples: the published catalog's, then saved help's.
fn pages() -> Result<Vec<Page>, String> {
    let catalog = std::fs::read(launch::checkout().join("../../site/src/data/help.json"))
        .map_err(|error| error.to_string())?;
    let catalog: Value = serde_json::from_slice(&catalog).map_err(|error| error.to_string())?;
    let mut pages = pages_of(&catalog)?;
    let env = launch::Environment::new().map_err(|error| error.to_string())?;
    let saved = match run(&env, &["help".into(), "saved".into()], &[]) {
        Ok(saved) => saved,
        Err(Failure::NotRun(reason)) => return Err(format!("saved help was refused: {reason}")),
        Err(Failure::Other(error)) => return Err(error),
        Err(Failure::Missing) => return Err("saved help asked a source".into()),
    };
    pages.extend(pages_of(
        saved.get("result").ok_or("saved help has no result")?,
    )?);
    pages.retain(|(_, examples)| !examples.is_empty());
    if pages.is_empty() {
        return Err("the help catalog contains no runnable examples".into());
    }
    Ok(pages)
}

/// What one page leaves: its failures, its key refusals, and a recording's folder.
type Outcome = (Vec<String>, Vec<String>, Option<tempfile::TempDir>);

/// Deal the pages round-robin to a fixed set of workers; each returns its own findings.
fn run_pages_keeping(
    pages: &[Page],
    each: impl Fn(&str, &[Vec<String>]) -> Outcome + Sync,
) -> Outcomes {
    std::thread::scope(|scope| {
        let each = &each;
        let workers: Vec<_> = (0..PARALLEL_PAGES)
            .map(|worker| {
                let share: Vec<&Page> = pages.iter().skip(worker).step_by(PARALLEL_PAGES).collect();
                scope.spawn(move || {
                    let mut found = (Vec::new(), Vec::new(), Vec::new());
                    for (page, examples) in share {
                        let (failed, keyed, kept) = each(page, examples);
                        found.0.extend(failed);
                        found.1.extend(keyed);
                        found.2.extend(kept);
                    }
                    found
                })
            })
            .collect();
        let mut found = (Vec::new(), Vec::new(), Vec::new());
        for worker in workers {
            match worker.join() {
                Ok((failed, keyed, kept)) => {
                    found.0.extend(failed);
                    found.1.extend(keyed);
                    found.2.extend(kept);
                }
                Err(_) => found.0.push("a help-example worker stopped".to_owned()),
            }
        }
        found
    })
}

/// All pages' failures, key refusals and recording folders.
type Outcomes = (Vec<String>, Vec<String>, Vec<tempfile::TempDir>);

fn run_pages(
    pages: &[Page],
    each: impl Fn(&str, &[Vec<String>]) -> (Vec<String>, Vec<String>) + Sync,
) -> (Vec<String>, Vec<String>) {
    let (failures, keyed, _) = run_pages_keeping(pages, |page, examples| {
        let (failed, keyed) = each(page, examples);
        (failed, keyed, None)
    });
    (failures, keyed)
}

/// Record every page live and save the replies of the pages whose examples all answered. When
/// every page answered, the saved replies are replaced; otherwise the answered pages' replies
/// are written over the old ones and the failures are reported, so a rerun can finish the rest.
fn record(pages: &[Page]) -> (Vec<String>, Vec<String>) {
    let (mut failures, keyed, kept) = run_pages_keeping(pages, record_page);
    let saved = launch::checkout().join("../../tests").join(SAVED_REPLIES);
    if failures.is_empty() {
        match std::fs::remove_dir_all(&saved) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => failures.push(format!("{}: {error}", saved.display())),
        }
    }
    let written = kept.iter().try_for_each(|page| {
        copy_tree(page.path(), &saved)?;
        // Replay reads this as today, so recorded publisher dates never age past their limits.
        std::fs::write(saved.join("today.txt"), format!("{}\n", today()))
    });
    if let Err(error) = written {
        failures.push(format!("{}: {error}", saved.display()));
    }
    (failures, keyed)
}

/// Record one page live, each example into its own folder because a recording folder accepts
/// one process, and keep the merged folder only when every example answered live and again from
/// the merged folder, so a passing outage never becomes a saved reply. Two more tries absorb such
/// an outage.
fn record_page(page: &str, examples: &[Vec<String>]) -> Outcome {
    let mut outcome = (vec![format!("help {page}: not recorded")], Vec::new(), None);
    for attempt in 0..3 {
        if attempt > 0 {
            std::thread::sleep(RETRY_PAUSE);
        }
        let scratch = match tempfile::Builder::new().prefix("biomcp-help-").tempdir() {
            Ok(scratch) => scratch,
            Err(error) => return (vec![format!("help {page}: {error}")], Vec::new(), None),
        };
        let (failed, keyed) = run_page(page, examples, Replies::Recording(scratch.path()));
        if !failed.is_empty() {
            outcome = (failed, keyed, None);
            continue;
        }
        let merged = tempfile::Builder::new()
            .prefix("biomcp-help-")
            .tempdir()
            .and_then(|merged| {
                for index in 0..examples.len() {
                    let example = scratch.path().join(index.to_string());
                    if example.exists() {
                        copy_tree(&example, merged.path())?;
                    }
                }
                Ok(merged)
            });
        let merged = match merged {
            Ok(merged) => merged,
            Err(error) => return (vec![format!("help {page}: {error}")], keyed, None),
        };
        // A recording is kept only when the page also passes replaying it.
        let (replayed, _) = run_page(page, examples, Replies::Saved(merged.path()));
        if replayed.is_empty() {
            return (failed, keyed, Some(merged));
        }
        let replayed = replayed
            .into_iter()
            .map(|failure| format!("{failure} (replaying it)"));
        outcome = (replayed.collect(), keyed, None);
    }
    outcome
}

fn copy_tree(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        if entry.file_name() == ".record-owner" {
            continue;
        }
        let destination = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_tree(&entry.path(), &destination)?;
        } else {
            std::fs::copy(entry.path(), destination)?;
        }
    }
    Ok(())
}

/// Today's UTC date as YYYY-MM-DD (civil-from-days, Howard Hinnant).
fn today() -> String {
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs());
    let days = i64::try_from(seconds / 86_400).unwrap_or(0) + 719_468;
    let era = days.div_euclid(146_097);
    let day_of_era = days - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted + 2) / 5 + 1;
    let month = if shifted < 10 {
        shifted + 3
    } else {
        shifted - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

/// Where a page's source replies come from.
#[derive(Clone, Copy)]
enum Replies<'a> {
    Live,
    Saved(&'a Path),
    /// A scratch folder that a live run records into, one subfolder per example.
    Recording(&'a Path),
}

impl Replies<'_> {
    fn globals(self, env: &launch::Environment, example: usize) -> Vec<String> {
        match self {
            Self::Live => Vec::new(),
            Self::Saved(folder) => env.globals(Some(folder), false),
            Self::Recording(folder) => vec![
                "--record".into(),
                folder.join(example.to_string()).to_string_lossy().into(),
            ],
        }
    }
}

/// Run one page's examples in order in a clean environment; return failures and key refusals.
fn run_page(
    page: &str,
    examples: &[Vec<String>],
    replies: Replies<'_>,
) -> (Vec<String>, Vec<String>) {
    let mut failures = Vec::new();
    let mut keyed = Vec::new();
    let env = match launch::Environment::new() {
        Ok(env) => env,
        Err(error) => return (vec![format!("help {page}: {error}")], keyed),
    };
    if let Replies::Recording(folder) = replies {
        let config = serde_json::json!({
            "command_timeout_seconds": RECORD_SECONDS,
            "sync_timeout_seconds": RECORD_SECONDS,
        });
        if let Err(error) = std::fs::create_dir_all(folder).and_then(|()| env.config(&config)) {
            return (vec![format!("help {page}: {error}")], keyed);
        }
    }
    let live = matches!(replies, Replies::Live);
    for (index, example) in examples.iter().enumerate() {
        let shown = format!("help {page}: biomcp {}", example.join(" "));
        let globals = replies.globals(&env, index);
        let mut outcome = run(&env, example, &globals);
        // Live, two retries absorb a publisher's passing outage, slowness or keyless rate limit;
        // a recording retries its whole page instead.
        for _ in 0..if live { 2 } else { 0 } {
            match &outcome {
                Err(Failure::Other(_)) => {}
                Err(Failure::NotRun(reason)) if reason != "no-key" => {}
                _ => break,
            }
            std::thread::sleep(RETRY_PAUSE);
            outcome = run(&env, example, &globals);
        }
        match outcome {
            Err(Failure::Missing) => failures.push(format!(
                "{shown}: no saved reply for this example; refresh them with `{REFRESH}`"
            )),
            Ok(reply) if reply.get("status").and_then(Value::as_str) == Some("absent") => {
                failures.push(format!("{shown} returned absent"));
            }
            Ok(_) => {}
            Err(Failure::NotRun(reason)) if live || reason == "no-key" => {
                keyed.push(format!("{shown} ({reason})"));
            }
            Err(Failure::NotRun(reason)) => failures.push(format!("{shown}: {reason}")),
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
            let words: Vec<&str> = command
                .get("command")
                .and_then(Value::as_array)
                .map(|words| words.iter().filter_map(Value::as_str).collect())
                .unwrap_or_default();
            let examples = match command.get("examples") {
                Some(calls) => serde_json::from_value(calls.clone()).map_err(|e| e.to_string())?,
                None => Vec::new(),
            };
            Ok((words.join(" "), examples))
        })
        .collect()
}

enum Failure {
    /// A source request had no saved reply.
    Missing,
    /// Every failing source refused for want of a key, a keyless rate limit or time.
    NotRun(String),
    Other(String),
}

fn run(env: &launch::Environment, args: &[String], globals: &[String]) -> Result<Value, Failure> {
    // Global options go before the command words.
    let full: Vec<String> = globals.iter().chain(args).cloned().collect();
    let output = env
        .command(env!("CARGO_BIN_EXE_biomcp"), &full)
        .output()
        .map_err(|error| Failure::Other(error.to_string()))?;
    let reply: Value = serde_json::from_slice(&output.stdout).unwrap_or(Value::Null);
    // `schema` and `health` take no global options and reach no source, so they run bare.
    if !globals.is_empty()
        && !output.status.success()
        && reply.get("status").and_then(Value::as_str) == Some("usage")
    {
        return run(env, args, &[]);
    }
    let mut reasons = Vec::new();
    collect_reasons(&reply, &mut reasons);
    // Replaying, a source with no saved reply says so, or reports itself offline.
    let replaying = globals.first().is_some_and(|flag| flag == "--replay");
    if reasons
        .iter()
        .any(|reason| reason == "replay-miss" || (replaying && reason == "offline"))
    {
        return Err(Failure::Missing);
    }
    if !output.status.success() {
        if let Some(reason) = refusal(&reasons) {
            return Err(Failure::NotRun(reason));
        }
        if let Some(sources) = failed_sources(&reply) {
            return Err(Failure::Other(format!("{}: {sources}", output.status)));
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

/// The sources a reply says failed, with their reasons, so a live failure names its source.
fn failed_sources(reply: &Value) -> Option<String> {
    let failed: Vec<String> = reply
        .get("sources")?
        .as_array()?
        .iter()
        .filter(|row| row.get("state").and_then(Value::as_str) == Some("failed"))
        .map(|row| {
            let field = |name| row.get(name).and_then(Value::as_str).unwrap_or("unknown");
            format!("{}: {}", field("source"), field("reason"))
        })
        .collect();
    (!failed.is_empty()).then(|| failed.join(", "))
}

/// The one reason every failing source gave, when it is a missing key, a keyless rate limit or
/// a publisher that did not answer in time: conditions of the gate run, not of the example.
fn refusal(reasons: &[String]) -> Option<String> {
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
