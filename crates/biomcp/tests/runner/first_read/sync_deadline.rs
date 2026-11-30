//! A stopped bundle transfer keeps the publisher's cause and can reuse a completed file.
use super::{Check, Stub, bodies, configured, invoke, words};
use crate::runner::transcript;
use libtest_mimic::Trial;
use serde_json::{Value, json};

const SYNC: &[&str] = &["sync", "orphadata"];
const AGES: &str = "en_product9_ages.xml";
const PREVALENCE: &str = "en_product9_prev.xml";

pub(super) fn trials() -> Vec<Trial> {
    vec![
        transcript::trial(
            "disease-orphadata/sync-deadline-retains-completed-download",
            || retain_completed().map_err(Into::into),
        ),
        transcript::trial(
            "disease-gene-validity/first-read-keeps-download-failure",
            || keep_failure().map_err(Into::into),
        ),
    ]
}

fn retain_completed() -> Check {
    let recorded = bodies("disease/orphadata-synthetic/orphadata")?;
    let mut held = false;
    let stub = Stub::for_source_with_held_response(
        "www.orphadata.com",
        "application/xml",
        move |request| {
            if request.contains(AGES) && !held {
                held = true;
                return Ok(None);
            }
            recorded
                .iter()
                .find(|(path, _)| request.contains(path))
                .map(|(_, body)| Some(body.clone()))
                .ok_or_else(|| format!("unexpected Orphadata request: {request}"))
        },
    )?;
    let (env, stub) = configured(stub, json!({"sync_timeout_seconds":15}))?;
    let failed = invoke(&env, words(SYNC), 4)?;
    let again = invoke(&env, words(SYNC), 0)?;
    let requests = stub.finish()?;
    if failed.pointer("/sources/0/reason") != Some(&json!("deadline-exceeded"))
        || failed.pointer("/next/0/args") != Some(&json!(SYNC))
        || failed.get("result").is_some()
        || again.get("status") != Some(&json!("complete"))
        || requests
            .iter()
            .filter(|(_, request)| request.contains(PREVALENCE))
            .count()
            != 1
        || requests
            .iter()
            .filter(|(_, request)| request.contains(AGES))
            .count()
            != 2
    {
        return Err(format!(
            "expected the retry to fetch the ages file only: {failed}; {again}; {requests:?}"
        ));
    }
    Ok(())
}

fn keep_failure() -> Check {
    let stub = Stub::with_length(
        "thegencc.org",
        |_| "text/csv",
        |_| Ok("truncated".into()),
        |_, bytes| bytes + 10,
    )?;
    let (env, stub) = configured(stub, json!({}))?;
    let read = words(&[
        "get",
        "disease",
        "MONDO:0019391",
        "gene-validity",
        "--source",
        "gencc",
    ]);
    let first = invoke(&env, read.clone(), 4)?;
    let again = invoke(&env, read, 4)?;
    let requests = stub.finish()?;
    if requests.len() != 1
        || [&first, &again].into_iter().any(|reply: &Value| {
            reply.pointer("/sources/0/state") != Some(&json!("failed"))
                || reply.pointer("/sources/0/reason") != Some(&json!("bad-reply"))
                || reply.get("local_error").is_some()
        })
    {
        return Err(format!(
            "the first-read backoff lost the download failure: {first}; {again}; {requests:?}"
        ));
    }
    Ok(())
}
