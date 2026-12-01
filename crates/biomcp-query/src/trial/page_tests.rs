//! Shape check: an earlier refusal survives a clean ClinicalTrials.gov page (synthetic page).
use super::{apply_page, ctgov, empty};
use biomcp_types::TrialSearch;

type Check = Result<(), Box<dyn std::error::Error>>;

#[test]
fn earlier_refusal_survives_a_clean_page() -> Check {
    let query: TrialSearch = serde_json::from_str(r#"{"query":"melanoma"}"#)?;
    let mut outcome = empty(&query);
    outcome.dropped = true;
    let page = ctgov::SearchPage {
        refusals: biomcp_adapters::Refusal::None,
        received: 0,
        items: Vec::new(),
        problems: Vec::new(),
        condition_word_mismatch: false,
        gene_contexts: Vec::new(),
        codon_only: Vec::new(),
        codon_error: None,
        total: Some(0),
        count_error: None,
        count_request: None,
        next: None,
    };
    apply_page(&query, &query, false, None, &mut outcome, page);
    assert!(outcome.dropped, "a clean page cleared an earlier refusal");
    Ok(())
}

#[test]
fn busy_cache_keeps_a_retry_for_the_unread_trial() -> Check {
    use crate::status::reason;
    use biomcp_fetch::{CacheError, RequestError};
    use biomcp_types::{Reason, Request, StepKind, TrialGet};

    let query: TrialGet = serde_json::from_str(r#"{"input":["NCT02296125","NCT01811710"]}"#)?;
    let busy = "NCT02296125".parse()?;
    let refused = "NCT01811710".parse()?;
    let mut outcome = super::get::empty(&query);
    super::get::say_unread(
        &query,
        &[
            (busy, reason(RequestError::Cache(CacheError::Busy))),
            (refused, Some(Reason::BadReply)),
        ],
        &mut outcome,
    );
    let Some(crate::next::Step(
        StepKind::Fresh,
        crate::Action::Run {
            request: Request::GetTrial(retry),
            fresh: true,
        },
        _,
    )) = outcome.next.first()
    else {
        return Err("busy cache lost its trial retry".into());
    };
    assert_eq!(retry.input(), [busy]);
    Ok(())
}
