//! A reply whose reported reasons are permanent cannot offer a fresh retry.
use biomcp_types::Reason;
use serde_json::Value;

pub(super) fn check(reply: &Value) -> Result<(), String> {
    let rows = reply
        .get("sources")
        .and_then(Value::as_array)
        .into_iter()
        .flatten();
    let reason = |row: &Value| -> Option<Reason> { row.get("reason")?.as_str()?.parse().ok() };
    let mut reasons = rows.clone().filter_map(reason).peekable();
    if reasons.peek().is_none()
        || reasons.any(Reason::allows_retry)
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
        return Err("next steps: a fresh retry is offered for permanent source reasons".into());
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
