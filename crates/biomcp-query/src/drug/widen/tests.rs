//! A label search whose name lookups all ran out of time is complete only when openFDA's own
//! answer is complete (1368); stale openFDA rows keep the search partial.
use super::{Saved, finish};
use crate::{Outcome, status};
use biomcp_types::{DrugSearch, Reason, ReplyData, Source, SourceNotice, SourceStatus, Status};

const TIMED_OUT: &str = "Name expansion timed out. Searched only the typed name.";

fn searched(openfda: SourceStatus) -> Outcome {
    let query: DrugSearch =
        serde_json::from_value(serde_json::json!({"query": "apixaban", "source": "openfda-label"}))
            .expect("label search");
    let saved: Saved<()> = Saved {
        names: vec![biodata::text!("apixaban")],
        sources: vec![biomcp_adapters::registry::outcome(
            Source::Mychem,
            SourceStatus::Failed(Some(Reason::DeadlineExceeded)),
        )],
        problems: Vec::new(),
        unsettled: Vec::new(),
        unfinished: true,
        left_out: Vec::new(),
        step: None,
        rejected: false,
    };
    let mut out = status::empty(ReplyData::PoolError { mismatch: false });
    out.sources.push(biomcp_adapters::registry::outcome(
        Source::OpenfdaLabel,
        openfda,
    ));
    status::search(&mut out);
    finish(
        &query,
        saved,
        "one label query, exact names first",
        &mut out,
    );
    out
}

fn name_notice(out: &Outcome) -> String {
    out.sources[0]
        .notices
        .iter()
        .find_map(|notice| match notice {
            SourceNotice::DrugNameSearch { message, .. } => Some(message.to_string()),
            _ => None,
        })
        .expect("name notice")
}

#[test]
fn complete_openfda_rows_keep_a_lookup_timeout_as_a_notice() {
    let out = searched(SourceStatus::Ok);
    assert_eq!(out.status(), Status::Complete);
    assert_eq!(name_notice(&out), TIMED_OUT);
}

#[test]
fn stale_openfda_rows_stay_partial_after_a_lookup_timeout() {
    let out = searched(SourceStatus::Stale(Some(Reason::DeadlineExceeded)));
    assert_eq!(out.status(), Status::Partial);
    assert_ne!(name_notice(&out), TIMED_OUT);
}
