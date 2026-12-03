//! Verify stale label rows through the public query and its isolated replay cache.
use biomcp_fetch::{Fetch, FetchConfig, Mode, ReplayCache};
use biomcp_query::{Ctx, Outcome, run};
use biomcp_test_support::{capture::copy_capture, wait::machine_wait};
use biomcp_types::{
    DrugSearch, DrugSource, Reason, Request, Source, SourceNotice, SourceState, Status,
};
use serde_json::Value;
use std::{path::PathBuf, time::Duration};

const REPLAY: &str = "drug/label-name-lookup-timeout";
const TIMEOUT_NOTICE: &str = "Name expansion timed out. Searched only the typed name.";

pub(super) fn check() -> Result<(), Box<dyn std::error::Error>> {
    let root = tempfile::tempdir()?;
    let case = root.path().join("case");
    let cache = ReplayCache::create_case_with_owners(&case, &[biomcp_query::store::OWNER])?;
    let query = Request::SearchDrug(DrugSearch::named(
        biodata::text!("apixaban"),
        DrugSource::OpenfdaLabel,
        3,
    )?);

    let current = root.path().join("current");
    copy_capture(REPLAY, &current, |_, _| {})?;
    let fresh = search(current, cache.clone(), &query)?;
    assert_eq!(fresh.status(), Status::Complete);
    assert_eq!(fresh.sources[0].state, SourceState::Ok);
    assert_eq!(name_notice(&fresh), Some(TIMEOUT_NOTICE));
    assert_lookup_timeout(&fresh);

    // Expire only the positive label reply. Keep the word-only query's cached absence.
    let db = rusqlite::Connection::open(case.join("replay.sqlite"))?;
    assert_eq!(
        db.execute(
            "UPDATE reply SET fresh_until = 0 WHERE source = 'openfda-label' AND status = 200",
            [],
        )?,
        1
    );

    let unavailable = root.path().join("unavailable");
    copy_capture(REPLAY, &unavailable, |source, record| {
        if source == Source::OpenfdaLabel.as_str() && record["exchanges"][0]["status"] == 200 {
            // An unavailable, non-retryable refresh exposes the retained label rows.
            record["exchanges"][0]["status"] = Value::from(501);
        }
    })?;
    let stale = search(unavailable, cache, &query)?;
    assert_eq!(stale.sources[0].state, SourceState::Stale);
    assert_eq!(stale.page.as_ref().map(|page| page.returned), Some(3));
    assert_lookup_timeout(&stale);
    assert_eq!(stale.status(), Status::Partial);
    assert_ne!(
        name_notice(&stale),
        Some(TIMEOUT_NOTICE),
        "stale labels must not take the complete-answer path"
    );
    Ok(())
}

fn search(
    dir: PathBuf,
    cache: ReplayCache,
    query: &Request,
) -> Result<Outcome, biomcp_fetch::FetchError> {
    let fetch = Fetch::open(FetchConfig {
        mode: Mode::Replay { dir },
        replay_cache: Some(cache),
        ..Default::default()
    })?;
    Ok(run(
        &Ctx {
            fetch: &fetch,
            budget: machine_wait(Duration::from_secs(20)),
            fresh: false,
            drug_name_limit: biomcp_query::DRUG_NAME_LIMIT,
            label_bytes: biomcp_query::LABEL_BYTES,
            fit_deadline: biomcp_query::FIT_DEADLINE,
            ncbi_email: None,
        },
        query,
    ))
}

fn name_notice(out: &Outcome) -> Option<&str> {
    out.sources[0]
        .notices
        .iter()
        .find_map(|notice| match notice {
            SourceNotice::DrugNameSearch { message, .. } => Some(message.as_ref()),
            _ => None,
        })
}

fn assert_lookup_timeout(out: &Outcome) {
    assert!(out.sources.iter().any(|row| {
        row.source == Source::Mychem
            && row.state == SourceState::Skipped
            && row.reason == Some(Reason::DeadlineExceeded)
    }));
}
