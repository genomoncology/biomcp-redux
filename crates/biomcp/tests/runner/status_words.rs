//! Check the completeness contract across all replayed entity replies and other commands.
use biomcp_types::{
    ArticleCards, ArticlePdfResult, CellLineCard, DrugSectionPart, DrugSections, GeneCards,
    ProteinCard, Reason, ResponseBody, Section, SourceOutcome, TrialCards,
};
use serde::Deserialize;
use serde_json::Value;

pub(super) fn check(reply: &Value) -> Result<(), String> {
    retry_steps(reply)?;
    let status = reply.get("status").and_then(Value::as_str);
    let sources = source_rows(reply);
    let failed = sources.iter().any(unread_source);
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
    let result = reply.get("result");
    let unread = || result.is_some_and(unread_section);
    match status {
        Some("absent") if sources.iter().any(|row| {
            // Some publisher lookups return a definitive 404 as failed/not-found on the wire.
            state(row) == Some("failed") && row.get("reason").and_then(Value::as_str) != Some("not-found")
        }) => Err("status words: an absent reply has a failed source read".into()),
        Some("failed") if !sources.is_empty() && sources.iter().all(|row| state(row) == Some("ok"))
            && !explained_file_failure(reply) => {
            Err("status words: a failed reply has only current source answers and no explained file failure".into())
        }
        Some("complete" | "absent") if result.is_some_and(|value| nested_failure(reply, value)) => {
            Err("status words: a complete or absent reply hides a nested failed status".into())
        }
        Some("complete") if skipped_requested(reply, sources) => {
            Err("status words: a complete reply skips a requested source".into())
        }
        Some("complete") if unread() => {
            Err("status words: a complete reply has a skipped or unavailable section".into())
        }
        Some("complete") if failed || entries > 0 => {
            Err("status words: a complete reply has a failed, stale or syncing source row or an incomplete entry".into())
        }
        Some("partial") if entries == 0 && (failed || unread() || !mixed_absence(reply)) => {
            Err("status words: a partial reply has no incomplete entry or named absent input".into())
        }
        Some("partial" | "complete") | None => Ok(()),
        Some(_) if entries > 0 => Err("status words: only a partial reply has incomplete entries".into()),
        Some(_) => Ok(()),
    }
}

fn explained_file_failure(reply: &Value) -> bool {
    if reply.get("schema").and_then(Value::as_str) != Some(ArticlePdfResult::SCHEMA) {
        return false;
    }
    // A successful metadata lookup can give the caller a URL whose file could not be saved.
    let file = reply
        .get("result")
        .and_then(|result| ArticlePdfResult::deserialize(result).ok());
    matches!(file, Some(ArticlePdfResult { file: Section::Unavailable { reason, .. } })
        if reason != Reason::Unavailable)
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
        && reply
            .get("problems")
            .and_then(Value::as_array)
            .is_none_or(Vec::is_empty)
        && items.iter().all(|item| {
            item.get("input").is_some_and(Value::is_string)
                && matches!(
                    item.get("status").and_then(Value::as_str),
                    Some("complete" | "absent")
                )
                && !any_node(item, &|row| is_source(row) && unread_source(row))
        })
        && absent.len() < items.len()
        && absent.iter().map(Some).eq(items
            .iter()
            .filter(|item| item.get("status").and_then(Value::as_str) == Some("absent"))
            .map(|item| item.get("input")))
}

fn unread_source(row: &Value) -> bool {
    matches!(state(row), Some("failed" | "stale" | "syncing"))
}

fn nested_failure(reply: &Value, result: &Value) -> bool {
    let schema = reply.get("schema").and_then(Value::as_str);
    match schema {
        Some(DrugSections::SCHEMA) => {
            result
                .get("parts")
                .and_then(Value::as_array)
                .is_some_and(|parts| {
                    parts.iter().any(|part| {
                        let Some(section) = part.get("reply") else {
                            return false;
                        };
                        (failed_status(section) || source_rows(section).iter().any(failed_source))
                            && DrugSectionPart::deserialize(part).is_ok()
                    })
                })
        }
        Some(
            GeneCards::SCHEMA | TrialCards::SCHEMA | ProteinCard::SCHEMA | ArticleCards::SCHEMA,
        ) => result
            .get("items")
            .and_then(Value::as_array)
            .is_some_and(|items| {
                items.iter().any(|item| {
                    failed_status(item)
                        || (schema == Some(GeneCards::SCHEMA)
                            && item
                                .pointer("/sections/clingen/data")
                                .is_some_and(|data| any_node(data, &failed_source)))
                })
            }),
        Some(CellLineCard::SCHEMA) => failed_status(result),
        // A health report's SourceHealth records describe its completed probes.
        _ => false,
    }
}

fn failed_source(node: &Value) -> bool {
    state(node) == Some("failed") && SourceOutcome::deserialize(node).is_ok()
}

fn failed_status(node: &Value) -> bool {
    node.get("status").and_then(Value::as_str) == Some("failed")
}

fn any_node(value: &Value, predicate: &impl Fn(&Value) -> bool) -> bool {
    match value {
        Value::Object(map) => {
            predicate(value) || map.values().any(|child| any_node(child, predicate))
        }
        Value::Array(items) => items.iter().any(|item| any_node(item, predicate)),
        _ => false,
    }
}

fn unread_section(value: &Value) -> bool {
    any_node(value, &|node| {
        node.get("use").is_none() && matches!(state(node), Some("skipped" | "unavailable"))
    })
}

fn skipped_requested(reply: &Value, sources: &[Value]) -> bool {
    let Some(query) = reply.get("query") else {
        return false;
    };
    sources
        .iter()
        .filter(|row| state(row) == Some("skipped"))
        .filter_map(|row| row.get("source").and_then(Value::as_str))
        .any(|source| {
            ["source", "section", "sections"]
                .into_iter()
                .filter_map(|key| query.get(key))
                .any(|selector| match selector {
                    Value::String(word) => word == source,
                    Value::Array(words) => words.iter().any(|word| word.as_str() == Some(source)),
                    _ => false,
                })
        })
}

fn state(row: &Value) -> Option<&str> {
    row.get("state").and_then(Value::as_str)
}

fn is_source(node: &Value) -> bool {
    node.get("use").is_some() && node.get("source").is_some()
}

fn source_rows(reply: &Value) -> &[Value] {
    reply
        .get("sources")
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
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
    let rows = source_rows(reply).iter();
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
