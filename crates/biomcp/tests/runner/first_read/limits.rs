//! Features gene-constraint and disease-gene-validity: a first read stopped by the local size
//! or time limit names that limit and offers the sync that fills the bundle, never `syncing` (1247),
//! and a timed-out one never reports the store busy (1256). Over typed MCP that sync is a `biomcp`
//! tool call (1258).
use super::{Check, GENCC_VALIDITY, Stub, configured, invoke, words};
use crate::runner::{
    configuration::cached, launch::fixtures, mcp::request, publication::Peer, transcript,
};
use libtest_mimic::Trial;
use serde_json::{Value, json};

const CONSTRAINT: &[&str] = &[
    "get",
    "gene",
    "TP53",
    "constraint",
    "--constraint-release",
    "v4.1",
    "--section-only",
];
const CONSTRAINT_SYNC: &[&str] = &["sync", "gnomad-constraint-v4.1"];
const CONSTRAINT_REPLAY: &str = "gene/constraint/release-selection";
const GENCC_SYNC: &[&str] = &["sync", "gencc"];
const GENCC_REPLAY: &str = "disease/gene-validity";

pub(super) fn trials() -> Vec<Trial> {
    vec![
        transcript::trial("gene-constraint/oversized-first-read-asks-for-sync", || {
            constraint_oversized().map_err(Into::into)
        }),
        transcript::trial("gene-constraint/timed-out-first-read-asks-for-sync", || {
            constraint_timed_out().map_err(Into::into)
        }),
        transcript::trial(
            "gene-constraint/typed-mcp-oversized-read-offers-a-sync-call",
            || constraint_over_mcp().map_err(Into::into),
        ),
        transcript::trial(
            "disease-gene-validity/oversized-first-read-asks-for-sync",
            || validity_oversized().map_err(Into::into),
        ),
        transcript::trial(
            "disease-gene-validity/timed-out-first-read-asks-for-sync",
            || validity_timed_out().map_err(Into::into),
        ),
        transcript::trial(
            "disease-gene-validity/held-mondo-check-keeps-stored-curations",
            || held_mondo_check().map_err(Into::into),
        ),
    ]
}

fn held_mondo_check() -> Check {
    let (env, gencc) = super::live("thegencc.org", "disease/gene-validity/gencc", json!({}))?;
    invoke(&env, words(GENCC_SYNC), 0)?;
    gencc.finish()?;

    let mydisease =
        Stub::for_source_with_held_response("mydisease.info", "application/json", |_| Ok(None))?;
    super::configure(
        &env,
        &mydisease,
        json!({"command_timeout_seconds":3,"disable_sources":["ols"]}),
    )?;
    let reply = invoke(
        &env,
        words(&[
            "get",
            "disease",
            "MONDO:0019391",
            "gene-validity",
            "--source",
            "gencc",
        ]),
        0,
    )?;
    mydisease.finish()?;
    if reply.get("status") != Some(&json!("partial"))
        || reply.pointer("/sources/0/reason") != Some(&json!("deadline-exceeded"))
        || reply.pointer("/sources/1/state") != Some(&json!("ok"))
        || reply.pointer("/page/total") != Some(&json!(2))
    {
        return Err(format!(
            "the MONDO check displaced stored curations: {reply}"
        ));
    }
    Ok(())
}

/// The recorded HGNC files and gnomAD table, by URL path.
fn constraint_bodies() -> Result<Vec<(String, String)>, String> {
    let mut found = Vec::new();
    for folder in ["hgnc", "gnomad"] {
        found.extend(super::bodies(&format!("{CONSTRAINT_REPLAY}/{folder}"))?);
    }
    Ok(found)
}

fn served(bodies: &[(String, String)], request: &str) -> Result<String, String> {
    bodies
        .iter()
        .find(|(path, _)| request.contains(path.as_str()))
        .map(|(_, body)| body.clone())
        .ok_or_else(|| format!("unexpected request: {request}"))
}

/// The gnomAD table declares its published 95,546,041 bytes; HGNC is served whole.
fn constraint_oversized() -> Check {
    let bodies = constraint_bodies()?;
    let stub = Stub::with_headers(
        &["storage.googleapis.com"],
        |_| "text/tab-separated-values",
        move |request| served(&bodies, request),
        |request, bytes| {
            if request.contains("constraint_metrics") {
                95_546_041
            } else {
                bytes
            }
        },
        |_| 200,
        |_| String::new(),
    )?;
    let (env, stub) = configured(stub, json!({"auto_sync_max_bytes":1_000_000}))?;
    // A partial gene card exits 0.
    let first = invoke(&env, words(CONSTRAINT), 0)?;
    let again = invoke(&env, words(CONSTRAINT), 0)?;
    let fresh = invoke(&env, words(&[CONSTRAINT, &["--fresh"]].concat()), 0)?;
    let requests = stub.finish()?;
    let tables = requests
        .iter()
        .filter(|(_, request)| request.contains("constraint_metrics"))
        .count();
    if tables != 1 {
        return Err(format!("expected one first table fetch: {requests:?}"));
    }
    for reply in [&first, &again, &fresh] {
        limited(reply, "gnomad", "too-large", "size limit", CONSTRAINT_SYNC)?;
    }
    served_after_sync(
        &env,
        CONSTRAINT_REPLAY,
        CONSTRAINT_SYNC,
        CONSTRAINT,
        |reply| reply.to_string().contains("ENST00000269305"),
    )
}

/// Over typed MCP, the oversized read's first next step is the `biomcp` tool's sync call, and
/// following it lets the same read answer with v4.1 MANE Select values (1258).
fn constraint_over_mcp() -> Check {
    let bodies = constraint_bodies()?;
    let stub = Stub::for_sources(
        &["storage.googleapis.com"],
        |_| "text/tab-separated-values",
        move |request| served(&bodies, request),
    )?;
    // The recorded v4.1 table is a few hundred bytes, over this first-read limit. The gene
    // names are already local, so only the constraint table is missing.
    let (env, stub) = configured(stub, json!({"auto_sync_max_bytes":100}))?;
    invoke(&env, words(&["sync", "hgnc"]), 0)?;
    let read = request(
        json!("read"),
        "tools/call",
        json!({"name":"gene","arguments":{"action":"get","get":{"id":"TP53",
            "section":"constraint","constraint_release":"v4.1","section_only":true}}}),
    );
    let mut server = Peer::with_globals(&env, &["--tool-mode".into(), "typed".into()])?;
    let result = (|| {
        server.send(&read)?;
        let first = typed(&server.next()?)?;
        let sync = json!({"kind":"sync","name":"biomcp",
            "arguments":{"args":CONSTRAINT_SYNC}});
        let gnomad = first
            .get("sources")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .find(|outcome| outcome.get("source") == Some(&json!("gnomad")));
        if gnomad.and_then(|outcome| outcome.get("reason")) != Some(&json!("too-large"))
            || first.pointer("/next/0") != Some(&sync)
        {
            return Err(format!("expected the MCP sync call first: {first}"));
        }
        let mut call = sync;
        call.as_object_mut().ok_or("call")?.remove("kind");
        server.send(&request(json!("sync"), "tools/call", call))?;
        let synced = typed(&server.next()?)?;
        if synced.get("status") != Some(&json!("complete")) {
            return Err(format!("the MCP sync failed: {synced}"));
        }
        server.send(&read)?;
        let again = typed(&server.next()?)?;
        let data = again.pointer("/result/items/0/sections/constraint/data");
        if again.get("status") != Some(&json!("complete"))
            || data.and_then(|data| data.get("version")) != Some(&json!("v4.1"))
            || data.and_then(|data| data.get("transcript")) != Some(&json!("ENST00000269305"))
            || data.and_then(|data| data.get("loeuf")) != Some(&json!(0.42))
        {
            return Err(format!("the sync did not serve the MCP read: {again}"));
        }
        Ok(())
    })();
    let stopped = server.finish();
    let fixture = stub.finish().map(drop);
    result.and(stopped).and(fixture)
}

fn typed(reply: &Value) -> Result<Value, String> {
    reply
        .pointer("/result/structuredContent")
        .cloned()
        .ok_or_else(|| format!("missing typed reply: {reply}"))
}

/// The gnomAD publisher never answers, so the first read runs out of time.
fn constraint_timed_out() -> Check {
    let bodies = constraint_bodies()?;
    let stub = Stub::for_source_with_held_response(
        "storage.googleapis.com",
        "text/tab-separated-values",
        move |request| {
            if request.contains("constraint_metrics") {
                Ok(None)
            } else {
                served(&bodies, request).map(Some)
            }
        },
    )?;
    let (env, stub) = configured(stub, json!({"command_timeout_seconds":3}))?;
    // A partial gene card exits 0; the read that spent its budget does not call the store busy (1256).
    let first = invoke(&env, words(CONSTRAINT), 0)?;
    let again = invoke(&env, words(CONSTRAINT), 0)?;
    stub.finish()?;
    for reply in [&first, &again] {
        limited(
            reply,
            "gnomad",
            "deadline-exceeded",
            "ran out of time",
            CONSTRAINT_SYNC,
        )?;
    }
    Ok(())
}

fn validity_oversized() -> Check {
    let stub = Stub::with_length(
        "thegencc.org",
        |_| "text/html",
        |_| Ok(String::new()),
        |_, _| 27_143_351,
    )?;
    let (env, stub) = configured(
        stub,
        json!({"auto_sync_max_bytes":1_000_000,"disable_sources":["ols"]}),
    )?;
    let first = invoke(&env, words(GENCC_VALIDITY), 4)?;
    let again = invoke(&env, words(GENCC_VALIDITY), 4)?;
    let requests = stub.finish()?;
    if requests.len() != 1 {
        return Err(format!("expected one first fetch: {requests:?}"));
    }
    for reply in [&first, &again] {
        limited(reply, "gencc", "too-large", "size limit", GENCC_SYNC)?;
    }
    // The recovery uses replay for both the hierarchy and the newly synced export.
    env.config(&json!({})).map_err(|error| error.to_string())?;
    served_after_sync(&env, GENCC_REPLAY, GENCC_SYNC, GENCC_VALIDITY, |reply| {
        reply
            .pointer("/page/returned")
            .and_then(Value::as_u64)
            .is_some_and(|rows| rows > 0)
    })
}

fn validity_timed_out() -> Check {
    let stub = Stub::for_source_with_held_response("thegencc.org", "text/html", |_| Ok(None))?;
    let (env, stub) = configured(
        stub,
        json!({"command_timeout_seconds":2,"disable_sources":["ols"]}),
    )?;
    // A failed source exits 4, not the busy-store 5 (1256).
    let first = invoke(&env, words(GENCC_VALIDITY), 4)?;
    let again = invoke(&env, words(GENCC_VALIDITY), 4)?;
    stub.finish()?;
    for reply in [&first, &again] {
        limited(
            reply,
            "gencc",
            "deadline-exceeded",
            "ran out of time",
            GENCC_SYNC,
        )?;
    }
    Ok(())
}

/// The source failed for the named limit, a size refusal names no retry delay, and the first
/// follow-up is the bundle's sync.
fn limited(reply: &Value, source: &str, reason: &str, cause: &str, sync: &[&str]) -> Check {
    let outcome = reply
        .get("sources")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .find(|outcome| outcome.get("source") == Some(&json!(source)))
        .ok_or_else(|| format!("missing {source} outcome: {reply}"))?;
    let notices = outcome
        .get("notices")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let notice = notices.iter().find(|notice| {
        notice
            .get("message")
            .and_then(Value::as_str)
            .is_some_and(|message| message.contains("first-read fetch") && message.contains(cause))
    });
    let delay = notice.and_then(|notice| notice.get("retry_after_seconds"));
    let delay_fits = if reason == "too-large" {
        delay.is_none()
    } else {
        delay.and_then(Value::as_u64).is_some_and(|delay| delay > 0)
    };
    if outcome.get("state") != Some(&json!("failed"))
        || outcome.get("reason") != Some(&json!(reason))
        || notice.is_none()
        || !delay_fits
        || reply.pointer("/next/0/args") != Some(&json!(sync))
        || reply.get("local_error").is_some()
    {
        return Err(format!(
            "expected {reason} and the sync call first: {reply}"
        ));
    }
    Ok(())
}

/// The offered sync fills the bundle, and the same read then answers.
fn served_after_sync(
    env: &crate::runner::launch::Environment,
    replay: &str,
    sync: &[&str],
    read: &[&str],
    answered: impl Fn(&Value) -> bool,
) -> Check {
    let recording = fixtures().join("replies").join(replay);
    let cache = env.root().join("case-cache");
    invoke(env, cached(sync, &cache, Some(&recording)), 0)?;
    let reply = invoke(env, cached(read, &cache, Some(&recording)), 0)?;
    if reply.get("status") != Some(&json!("complete")) || !answered(&reply) {
        return Err(format!("the sync did not serve the read: {reply}"));
    }
    Ok(())
}
