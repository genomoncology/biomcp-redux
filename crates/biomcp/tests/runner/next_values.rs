//! Every record a next step or a correction names comes from the request or the reply.
//!
//! Models copy a suggested call exactly, so a step that carries an example ID or a schema
//! minimum, such as `--civic-profile 1`, sends them to the wrong record (1251, 1255). A
//! step's words must appear in the call, in BioMCP's reply outside its steps, or, unless a
//! bare number, in the source replies the case recorded. Not checked: command vocabulary the schemas list
//! (sources, sections, kinds); bracketed placeholders such as `<N>`; state BioMCP mints for a
//! continuation (`MINTED`); help steps, which only name commands; and bare numbers outside
//! record selectors, which size, place or code a read (limits, offsets, pages, SEER codes)
//! rather than choose its record.
use serde_json::Value;
use std::{collections::BTreeSet, path::Path};

/// Options whose value BioMCP mints for the next call: cursors, pools and snapshots.
const MINTED: &[&str] = &[
    "next_page",
    "snapshot",
    "bundle_revision",
    "civic_cursor",
    "pool",
];

/// Fail when a step in `reply` carries a value found in neither the call nor the replies.
pub(super) fn check(
    request: &Value,
    reply: &Value,
    vocabulary: &BTreeSet<String>,
    replay: Option<&Path>,
) -> Result<(), String> {
    let mut steps = Vec::new();
    collect_steps(reply, &mut steps);
    if steps.is_empty() {
        return Ok(());
    }
    let mut known = String::new();
    text(request, false, &mut known);
    text(reply, true, &mut known);
    let mut recorded = None;
    for step in steps {
        for (option, value) in values(step) {
            // A fill-in such as `<text>` is a placeholder by its brackets, as in `options`.
            if MINTED.contains(&option.as_str()) || value.starts_with('<') && value.ends_with('>') {
                continue;
            }
            for word in value.split([' ', ',']) {
                let word = word
                    .trim_matches(|c: char| !c.is_alphanumeric())
                    .to_lowercase();
                let bare_number = word.chars().all(|c| c.is_ascii_digit());
                if word.is_empty()
                    || vocabulary.contains(&word)
                    || bare_number && !selects_record(&option)
                    || found(&known, &word, bare_number)
                    // Every source reply holds small numbers, so an ID number must be shown.
                    || !bare_number
                        && recorded
                            .get_or_insert_with(|| replies(replay))
                            .contains(&word)
                {
                    continue;
                }
                return Err(format!(
                    "next step carries {word:?}, found in neither the request nor the reply: {step}"
                ));
            }
        }
    }
    Ok(())
}

/// A positional input, or an option that names one record by its ID, index or profile.
fn selects_record(option: &str) -> bool {
    matches!(option, "" | "id" | "input")
        || ["_id", "_index", "_profile"]
            .iter()
            .any(|end| option.ends_with(end))
}

/// A bare number must stand alone in the text; other words may sit inside a longer value.
fn found(text: &str, word: &str, bare_number: bool) -> bool {
    if !bare_number {
        return text.contains(word);
    }
    text.match_indices(word).any(|(at, _)| {
        let before = text.get(..at).and_then(|head| head.chars().next_back());
        let after = text
            .get(at + word.len()..)
            .and_then(|tail| tail.chars().next());
        [before, after]
            .into_iter()
            .all(|c| c.is_none_or(|c| !c.is_ascii_alphanumeric()))
    })
}

/// Lower-case scalars, one per line, skipping steps when they are the reply's own.
fn text(value: &Value, skip_steps: bool, out: &mut String) {
    match value {
        Value::String(item) => {
            out.push_str(&item.to_lowercase());
            out.push('\n');
        }
        Value::Number(number) => {
            out.push_str(&number.to_string());
            out.push('\n');
        }
        Value::Array(items) => items.iter().for_each(|item| text(item, skip_steps, out)),
        Value::Object(fields) => {
            for (name, item) in fields {
                if !(skip_steps && name == "next") {
                    text(item, skip_steps, out);
                }
            }
        }
        Value::Bool(_) | Value::Null => {}
    }
}

/// Every recorded source reply of the case, lower-cased.
fn replies(replay: Option<&Path>) -> String {
    fn read(path: &Path, out: &mut String) {
        if path.is_dir() {
            for entry in std::fs::read_dir(path).into_iter().flatten().flatten() {
                read(&entry.path(), out);
            }
        } else if let Ok(body) = std::fs::read_to_string(path) {
            out.push_str(&body.to_lowercase());
        }
    }
    let mut out = String::new();
    if let Some(path) = replay {
        read(path, &mut out);
    }
    out
}

/// Every step object under a `next` field, at any depth.
fn collect_steps<'a>(value: &'a Value, steps: &mut Vec<&'a Value>) {
    match value {
        Value::Object(fields) => {
            for (name, item) in fields {
                match (name.as_str(), item) {
                    ("next", Value::Array(items)) => {
                        steps.extend(items.iter().filter(|item| item.is_object()));
                    }
                    _ => collect_steps(item, steps),
                }
            }
        }
        Value::Array(items) => items.iter().for_each(|item| collect_steps(item, steps)),
        _ => {}
    }
}

/// Each value a step carries with the option it belongs to (`""` for a positional input):
/// CLI words, typed arguments other than the action, and option values that are not
/// placeholders.
fn values(step: &Value) -> Vec<(String, String)> {
    let mut values = Vec::new();
    if step.get("name").and_then(Value::as_str) == Some("help") {
        return values;
    }
    if let Some(args) = step.get("args").and_then(Value::as_array) {
        words(args, &mut values);
    }
    if let Some(arguments) = step.get("arguments") {
        scalars("", arguments, &mut values);
    }
    if let Some(options) = step.get("options").and_then(Value::as_object) {
        for (name, value) in options {
            if let Some(value) = value.as_str()
                && !(value.starts_with('<') && value.ends_with('>'))
            {
                values.push((key(name), value.to_owned()));
            }
        }
    }
    values
}

/// CLI words: global options, two command words, positional inputs, then options. A help
/// step carries no values.
fn words(args: &[Value], values: &mut Vec<(String, String)>) {
    let mut command = 0;
    let mut option = String::new();
    for word in args.iter().filter_map(Value::as_str) {
        if let Some(name) = word.strip_prefix("--") {
            match name.split_once('=') {
                Some((name, value)) => values.push((key(name), value.to_owned())),
                None => option = key(name),
            }
        } else if !option.is_empty() {
            values.push((std::mem::take(&mut option), word.to_owned()));
        } else if command < 2 {
            if word == "help" {
                values.clear();
                return;
            }
            command += 1;
        } else {
            values.push((String::new(), word.to_owned()));
        }
    }
}

fn scalars(name: &str, value: &Value, values: &mut Vec<(String, String)>) {
    match value {
        Value::String(text) => values.push((name.to_owned(), text.clone())),
        Value::Number(number) => values.push((name.to_owned(), number.to_string())),
        Value::Array(items) if name == "args" => words(items, values),
        Value::Array(items) => items.iter().for_each(|item| scalars(name, item, values)),
        Value::Object(fields) => {
            for (field, item) in fields {
                if field != "action" {
                    scalars(field, item, values);
                }
            }
        }
        Value::Bool(_) | Value::Null => {}
    }
}

fn key(option: &str) -> String {
    option.trim_start_matches('-').replace('-', "_")
}
