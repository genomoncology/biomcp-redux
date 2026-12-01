//! Check the completeness contract across all replayed entity replies and other commands.
use biomcp_types::{Reason, SourceOutcome};
use serde::Deserialize;
use serde_json::Value;

pub(super) fn check(reply: &Value) -> Result<(), String> {
    retry_steps(reply)?;
    let status = reply.get("status").and_then(Value::as_str);
    let failed = reply
        .get("sources")
        .and_then(Value::as_array)
        .is_some_and(|rows| rows.iter().any(unread_source));
    let listed = reply
        .get("incomplete")
        .and_then(Value::as_array)
        .map_or(&[][..], Vec::as_slice);
    for entry in listed {
        let at = entry.get("at").and_then(Value::as_str).unwrap_or_default();
        // The research fetch tool's metadata is the reply without `result`, which it renders as
        // text, so only there can a `/result` pointer go unchecked.
        let moved = reply.get("result").is_none() && at.starts_with("/result/");
        if !at.starts_with('/') || (!moved && reply.pointer(at).is_none()) {
            return Err(format!(
                "status words: incomplete entry {at:?} points at nothing in the reply"
            ));
        }
    }
    let entries = listed.len();
    let unread = reply.get("result").is_some_and(unread_section);
    match status {
        Some("complete") if unread => {
            Err("status words: a complete reply has a skipped or unavailable section".into())
        }
        Some("complete") if failed || entries > 0 => {
            Err("status words: a complete reply has a failed, stale or syncing source row or an incomplete entry".into())
        }
        Some("partial") if entries == 0 && (failed || unread || !mixed_absence(reply)) => {
            Err("status words: a partial reply has no incomplete entry or named absent input".into())
        }
        Some("partial" | "complete") | None => Ok(()),
        Some(_) if entries > 0 => Err("status words: only a partial reply has incomplete entries".into()),
        Some(_) => Ok(()),
    }
}

fn mixed_absence(reply: &Value) -> bool {
    let Some((absent, items)) = reply
        .get("absent")
        .and_then(Value::as_array)
        .zip(reply.pointer("/result/items").and_then(Value::as_array))
    else {
        return false;
    };
    !absent.is_empty()
        && !reply
            .get("problems")
            .and_then(Value::as_array)
            .is_some_and(|problems| !problems.is_empty())
        && items.iter().all(|item| {
            item.get("input").is_some_and(Value::is_string)
                && matches!(
                    item.get("status").and_then(Value::as_str),
                    Some("complete" | "absent")
                )
                && !has_unread_source(item)
        })
        && absent.len() < items.len()
        && absent.iter().map(Some).eq(items
            .iter()
            .filter(|item| item.get("status").and_then(Value::as_str) == Some("absent"))
            .map(|item| item.get("input")))
}

fn unread_source(row: &Value) -> bool {
    matches!(
        row.get("state").and_then(Value::as_str),
        Some("failed" | "stale" | "syncing")
    )
}

fn has_unread_source(value: &Value) -> bool {
    match value {
        Value::Object(map) => {
            (map.contains_key("use") && unread_source(value)) || map.values().any(has_unread_source)
        }
        Value::Array(items) => items.iter().any(has_unread_source),
        _ => false,
    }
}

fn unread_section(value: &Value) -> bool {
    match value {
        Value::Object(map) => {
            (!map.contains_key("use")
                && matches!(
                    map.get("state").and_then(Value::as_str),
                    Some("skipped" | "unavailable")
                ))
                || map.values().any(unread_section)
        }
        Value::Array(items) => items.iter().any(unread_section),
        _ => false,
    }
}

/// Check every reply in one command's output, a JSON document or JSON lines such as MCP frames,
/// so runner trials obey the same rule as cases (1059). Output that is not JSON has no reply.
pub(super) fn check_output(stdout: &[u8]) -> Result<(), String> {
    let documents: Vec<Value> = match serde_json::from_slice(stdout) {
        Ok(value) => vec![value],
        Err(_) => stdout
            .split(|byte| *byte == b'\n')
            .filter_map(|line| serde_json::from_slice(line).ok())
            .collect(),
    };
    documents.iter().try_for_each(replies)
}

/// Every object with a `schema` and a `status` word is a reply, wherever it sits.
fn replies(value: &Value) -> Result<(), String> {
    match value {
        Value::Object(map) => {
            if map.get("schema").is_some_and(Value::is_string)
                && map.get("status").is_some_and(Value::is_string)
            {
                return check(value);
            }
            map.values().try_for_each(replies)
        }
        Value::Array(items) => items.iter().try_for_each(replies),
        _ => Ok(()),
    }
}

/// A fresh retry needs a source that can benefit from another read now.
fn retry_steps(reply: &Value) -> Result<(), String> {
    let rows = reply
        .get("sources")
        .and_then(Value::as_array)
        .into_iter()
        .flatten();
    let reason = |row: &Value| -> Option<Reason> { row.get("reason")?.as_str()?.parse().ok() };
    let mut reasons = rows
        .clone()
        .filter_map(|row| reason(row).map(|reason| (row, reason)))
        .peekable();
    if reasons.peek().is_none()
        || reasons.any(|(row, reason)| {
            let waiting =
                SourceOutcome::deserialize(row).is_ok_and(|source| source.publisher_wait());
            reason.allows_retry(waiting)
        })
        || rows
            .filter(|row| reason(row).is_none())
            .any(|row| row.get("state").and_then(Value::as_str) == Some("stale"))
    {
        return Ok(());
    }
    if ["/next", "/error/next"].iter().any(|path| {
        reply
            .pointer(path)
            .and_then(Value::as_array)
            .is_some_and(|steps| steps.iter().any(fresh))
    }) {
        return Err(
            "next steps: a fresh retry is offered when the source cannot be retried now".into(),
        );
    }
    Ok(())
}

fn fresh(step: &Value) -> bool {
    step.get("kind").and_then(Value::as_str) == Some("fresh")
        || ["/args", "/arguments/args"].iter().any(|path| {
            step.pointer(path)
                .and_then(Value::as_array)
                .is_some_and(|args| {
                    args.iter()
                        .take_while(|arg| arg.as_str() != Some("--"))
                        .any(|arg| arg.as_str() == Some("--fresh"))
                })
        })
}
