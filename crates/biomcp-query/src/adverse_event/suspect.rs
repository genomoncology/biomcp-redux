//! Keep a FAERS candidate-cap refusal distinct from an empty report search.
use crate::{Outcome, next, status};
use biomcp_adapters::faers::CandidateCap;
use biomcp_types::{
    AdverseEventPage, AdverseEventSearch, Reason, ReplyBody, Request, Source, SourceOutcome,
    StepKind,
};

pub(super) fn capped(
    query: &AdverseEventSearch,
    mut report: SourceOutcome,
    cap: CandidateCap,
) -> Outcome {
    let mut out = status::empty(AdverseEventPage::into_reply(
        query.with_reported_drug_role(),
        None,
    ));
    report.count = Some(cap.total);
    report.guide(cap.guidance());
    match cap.day {
        Ok(Some(day)) => {
            if let Some(narrow) =
                next::checked(query.on_receipt_day(day), Source::Faers, &mut out.problems)
            {
                report.guide(format!("The receipt day {day} fits the candidate cap."));
                out.next.push(next::Step::run(
                    StepKind::Configure,
                    &[Source::Faers],
                    Request::SearchAdverseEvent(narrow),
                    false,
                ));
            }
        }
        Ok(None) => report.guide("No receipt day in this search was verified within the cap."),
        Err(_) => report.guide("FAERS receipt-date counts were unavailable for a narrower search."),
    }
    out.sources.push(report);
    out.dropped = true;
    status::missing(
        &mut out,
        biodata::text!("/sources/0"),
        Source::Faers,
        Some(Reason::OutOfScope),
    );
    status::search(&mut out);
    out
}
