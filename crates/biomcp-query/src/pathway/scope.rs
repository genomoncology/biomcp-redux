use crate::status;
use biomcp_fetch::{LegReport, RequestError};
use biomcp_types::{Reason, Source, SourceNotice, SourceOutcome, SourceStatus};

pub(super) fn error(error: RequestError) -> bool {
    status::reason(error) == Some(Reason::OutOfScope)
}

pub(super) fn report(
    source: Source,
    leg: LegReport,
    failure: Option<RequestError>,
) -> SourceOutcome {
    let mut outcome = status::source(source, leg, failure);
    if failure.is_some_and(error) {
        let message = if source == Source::Reactome {
            "BioMCP reads human Reactome pathways only."
        } else {
            "BioMCP reads human WikiPathways pathways only."
        };
        outcome.set_status(SourceStatus::Skipped(Some(Reason::OutOfScope)));
        outcome.notices.push(SourceNotice::RequestGuidance {
            data_date: None,
            message: message.into(),
            retry_after_seconds: None,
        });
    }
    outcome
}
