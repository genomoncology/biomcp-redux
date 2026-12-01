//! An explicitly empty complete result needs an asserted explanation.
use super::{Assertion, Expectations};
use serde_json::Value;

const TOTALS: &[&str] = &["/page/total", "/result/page/total", "/result/total"];
const PAGE_COUNTS: &[&str] = &["/page/returned", "/result/page/returned"];
const COLLECTIONS: &[&str] = &["/result/items", "/result/assertions", "/result/regions"];

pub(super) fn validate(expectations: Expectations<'_>) -> Result<Expectations<'_>, String> {
    let mut complete = false;
    let mut empty = false;
    let mut has_rows = false;
    let mut explained = false;
    for (pointer, _, assertions) in &expectations {
        for assertion in assertions {
            complete |= matches!(assertion, Assertion::Equals(value) if *pointer == "/status" && value.as_str() == Some("complete"));
            if TOTALS.contains(pointer) || PAGE_COUNTS.contains(pointer) {
                empty |= matches!(assertion, Assertion::Equals(value) if value.as_u64() == Some(0));
            }
            if TOTALS.contains(pointer) {
                has_rows |= matches!(assertion, Assertion::Equals(value) if value.as_u64().is_some_and(|n| n > 0));
            }
            if COLLECTIONS.iter().any(|path| {
                pointer
                    .strip_prefix(*path)
                    .is_some_and(|suffix| suffix.is_empty() || suffix.starts_with('/'))
            }) {
                empty |= COLLECTIONS.contains(pointer)
                    && matches!(
                        assertion,
                        Assertion::Count(0) | Assertion::Equals(Value::Array(_))
                    )
                    && !positive(assertion);
                has_rows |= positive(assertion);
            }
            explained |= explanation(pointer, assertion);
        }
    }
    if complete && empty && !has_rows && !explained {
        return Err("complete empty result requires an asserted notice, hint or reason".into());
    }
    Ok(expectations)
}

fn positive(assertion: &Assertion<'_>) -> bool {
    match assertion {
        Assertion::Count(count) => *count > 0,
        Assertion::Equals(Value::Array(values))
        | Assertion::IncludesAllOf(Value::Array(values)) => !values.is_empty(),
        Assertion::Equals(value) | Assertion::Includes(value) => !value.is_null(),
        Assertion::RankOf(..) => true,
        _ => false,
    }
}

fn explanation(pointer: &str, assertion: &Assertion<'_>) -> bool {
    let value = match assertion {
        Assertion::Equals(value) | Assertion::Includes(value) | Assertion::IncludesAllOf(value) => {
            *value
        }
        _ => return false,
    };
    match pointer.rsplit('/').next() {
        Some("reason" | "hint" | "notice") => contains_text(value),
        Some("message" | "data_date") if pointer.contains("/notices/") => contains_text(value),
        Some("notices") => value.as_array().is_some_and(|notices| {
            notices.iter().any(|notice| {
                ["message", "data_date"]
                    .iter()
                    .any(|field| notice.get(*field).is_some_and(contains_text))
            })
        }),
        Some("excluded") => value.get("reason").is_some_and(contains_text),
        Some("included_in") if pointer.starts_with("/result/included_only/") => {
            contains_text(value)
        }
        _ => false,
    }
}

fn contains_text(value: &Value) -> bool {
    match value {
        Value::String(text) => !text.trim().is_empty(),
        Value::Array(items) => items.iter().any(contains_text),
        _ => false,
    }
}
