use super::*;

// The current name providers have no replayable syncing response.
#[test]
fn name_fallback_retains_unfinished_lookups() {
    let source = DrugSource::Mychem.source();
    let row = |state| biomcp_adapters::registry::outcome(source, state);
    let stale = SourceStatus::Stale(Some(Reason::Unavailable));
    let mut out = status::empty(ReplyData::PoolError { mismatch: false });
    out.sources.push(row(SourceStatus::Ok));
    retain_unfinished(&mut out, vec![row(SourceStatus::Syncing), row(stale)]);
    assert_eq!(out.sources.len(), 3);
    assert_eq!(out.sources[0].status(), SourceStatus::Ok);
    assert_eq!(
        out.sources[1].status(),
        SourceStatus::Skipped(Some(Reason::Syncing))
    );
    assert_eq!(
        out.sources[2].status(),
        SourceStatus::Skipped(Some(Reason::Unavailable))
    );
}
