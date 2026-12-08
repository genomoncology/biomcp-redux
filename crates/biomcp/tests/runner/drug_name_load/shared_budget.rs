//! Every read a name lookup makes shares one budget: a phrase read and a record read that each
//! fit their own share but together outlast `drug_name_lookup_seconds` fall back and say so; a
//! record read that fails falls back and says so too (1420 review).
use super::super::{
    configuration::{cached, invoke},
    launch::Environment,
    response_cases::copy_capture,
};
use serde_json::{Value, json};

/// Each slow read takes most of the record step's 6 seconds (three quarters of the 8-second
/// lookup), so the two reads fit only when each starts a fresh budget.
const READ_MS: u64 = 4_500;

pub(super) fn trials() -> [libtest_mimic::Trial; 2] {
    [
        super::super::transcript::trial("drug-name-search/lookup-reads-share-one-budget", || {
            shared_budget().map_err(Into::into)
        }),
        super::super::transcript::trial("drug-name-search/failed-record-read-is-partial", || {
            failed_read().map_err(Into::into)
        }),
    ]
}

/// The phrase read answers, then the record read fails: the names are the phrase read's guess.
fn failed_read() -> Result<(), String> {
    let env = Environment::new().map_err(|e| e.to_string())?;
    let recordings = env.root().join("replay");
    copy_capture("search/drug-names", &recordings, |source, reply| {
        let record_read = reply
            .get("url")
            .and_then(Value::as_str)
            .is_some_and(|url| url.contains("/COMMONTHERAPYA-UHFFFAOYSA-N"));
        if source == "mychem"
            && record_read
            && let Some(exchanges) = reply.get_mut("exchanges").and_then(Value::as_array_mut)
            && let Some(mut failure) = exchanges.first().cloned()
            && let Some(status) = failure.get_mut("status")
        {
            *status = json!(500);
            *exchanges = vec![failure.clone(), failure.clone(), failure];
        }
    })
    .map_err(|e| e.to_string())?;
    let reply = search(&env, &recordings)?;
    if reply.get("status") != Some(&json!("partial"))
        || !reply.to_string().contains("name lookup failed")
        || reply.pointer("/page/total") != Some(&Value::from(2))
    {
        return Err(format!(
            "a failed record read was not partial with the phrase names: {reply}"
        ));
    }
    Ok(())
}

fn search(env: &Environment, recordings: &std::path::Path) -> Result<Value, String> {
    let args = cached(
        &["search", "trial", "Common therapy"],
        &env.root().join("case"),
        Some(recordings),
    );
    invoke(env, args, 0)
}

fn shared_budget() -> Result<(), String> {
    let env = Environment::new().map_err(|e| e.to_string())?;
    let recordings = env.root().join("replay");
    copy_capture("search/drug-names", &recordings, |source, reply| {
        let slow = reply.get("url").and_then(Value::as_str).is_some_and(|url| {
            url.contains("q=%22Common%20therapy%22") || url.contains("/COMMONTHERAPYA-UHFFFAOYSA-N")
        });
        if source == "mychem"
            && slow
            && let Some(delay) = reply.pointer_mut("/exchanges/0/delay_ms")
        {
            *delay = json!(READ_MS);
        }
    })
    .map_err(|e| e.to_string())?;
    let reply = search(&env, &recordings)?;
    if reply.get("status") != Some(&json!("partial"))
        // The record read runs out of time; it may surface as a deadline or as a failed read.
        || !reply.to_string().contains("The name lookup")
        || reply.pointer("/page/total") != Some(&Value::from(2))
    {
        return Err(format!(
            "a lookup past its budget was not partial with the phrase names: {reply}"
        ));
    }
    Ok(())
}
