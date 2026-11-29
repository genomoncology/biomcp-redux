//! Every value a next step or a correction carries comes from the request or the reply.
//!
//! Models copy a suggested call exactly, so a step that carries an example ID or a schema
//! minimum, such as `--civic-profile 1`, sends them to the wrong record. Words the command
//! vocabulary lists (sources, sections, kinds) and option placeholders such as `<N>` are not
//! values. Help steps only name commands and are skipped.
use serde_json::Value;
use std::collections::BTreeSet;

/// Fail when a step in `reply` carries a value found in neither `request` nor the reply.
pub(super) fn check(
    request: &Value,
    reply: &Value,
    vocabulary: &BTreeSet<String>,
) -> Result<(), String> {
    let mut steps = Vec::new();
    collect_steps(reply, &mut steps);
    if steps.is_empty() {
        return Ok(());
    }
    let mut known = Known::default();
    known.add(request, false);
    known.add(reply, true);
    for step in steps {
        for value in values(step) {
            if !known.contains(&value, vocabulary) {
                return Err(format!(
                    "next step carries {value:?}, found in neither the request nor the reply: {step}"
                ));
            }
        }
    }
    Ok(())
}

/// Scalars of the request and the reply outside its steps, and each page's next start.
#[derive(Default)]
struct Known {
    exact: BTreeSet<String>,
    text: Vec<String>,
}

impl Known {
    fn add(&mut self, value: &Value, skip_steps: bool) {
        match value {
            Value::String(text) => {
                let text = text.to_lowercase();
                self.exact.insert(text.clone());
                // A CLI option may carry its value as `--name=value`.
                if let Some((_, value)) = text.split_once('=') {
                    self.exact.insert(value.to_owned());
                }
                self.text.push(text);
            }
            Value::Number(number) => {
                self.exact.insert(number.to_string());
            }
            Value::Array(items) => items.iter().for_each(|item| self.add(item, skip_steps)),
            Value::Object(fields) => {
                // The next page starts where this one ends.
                let number = |name| fields.get(name).and_then(Value::as_u64);
                if let Some(offset) = number("offset") {
                    for width in [number("returned"), number("limit")].into_iter().flatten() {
                        self.exact.insert((offset + width).to_string());
                    }
                }
                for (name, item) in fields {
                    if !(skip_steps && name == "next") {
                        self.add(item, skip_steps);
                    }
                }
            }
            Value::Bool(_) | Value::Null => {}
        }
    }

    fn contains(&self, value: &str, vocabulary: &BTreeSet<String>) -> bool {
        let value = value.to_lowercase();
        self.exact.contains(&value)
            || vocabulary.contains(&value)
            || value.chars().any(|c| !c.is_ascii_digit())
                && value.chars().count() >= 3
                && self.text.iter().any(|text| text.contains(&value))
    }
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

/// The values a step carries: CLI words after the command that are not options, typed
/// argument scalars other than the action, and option values that are not placeholders.
fn values(step: &Value) -> Vec<String> {
    let mut values = Vec::new();
    if let Some(args) = step.get("args").and_then(Value::as_array) {
        let words: Vec<&str> = args.iter().filter_map(Value::as_str).collect();
        if words.first() == Some(&"help") {
            return values;
        }
        for word in words.iter().skip(2) {
            match word.strip_prefix("--") {
                Some(option) => values.extend(option.split_once('=').map(|(_, v)| v.to_owned())),
                None if *word != "-" => values.push((*word).to_owned()),
                None => {}
            }
        }
    }
    if step.get("name").and_then(Value::as_str) != Some("help")
        && let Some(arguments) = step.get("arguments")
    {
        scalars(arguments, &mut values);
    }
    if let Some(options) = step.get("options").and_then(Value::as_object) {
        values.extend(
            options
                .values()
                .filter_map(Value::as_str)
                .filter(|text| !(text.starts_with('<') && text.ends_with('>')))
                .map(str::to_owned),
        );
    }
    values
}

fn scalars(value: &Value, values: &mut Vec<String>) {
    match value {
        Value::String(text) => values.push(text.clone()),
        Value::Number(number) => values.push(number.to_string()),
        Value::Array(items) => items.iter().for_each(|item| scalars(item, values)),
        Value::Object(fields) => {
            for (name, item) in fields {
                if name != "action" {
                    scalars(item, values);
                }
            }
        }
        Value::Bool(_) | Value::Null => {}
    }
}
