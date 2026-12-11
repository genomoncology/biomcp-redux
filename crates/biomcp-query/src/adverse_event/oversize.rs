//! Name why a FAERS report reply was too large to read, and what can still be asked (1475).
use crate::{Outcome, next, status};
use biomcp_fetch::RequestError;
use biomcp_types::{AdverseEventDrugRole, AdverseEventSearch, Reason, Request, Source, StepKind};

/// openFDA sends each report whole, with every drug entry it lists. Some reports list hundreds,
/// so even the newest day of a widely used drug can exceed BioMCP's reply size limit.
const WHOLE: &str = "FAERS's reply exceeded BioMCP's reply size limit: openFDA sends each report \
                     whole, with every drug it lists.";

/// Only FAERS reports carry every drug entry, so only a FAERS reply gets this explanation.
pub(super) fn explain(query: &AdverseEventSearch, error: Option<RequestError>, out: &mut Outcome) {
    if query.source().source() != Source::Faers
        || error.and_then(status::reason) != Some(Reason::TooLarge)
    {
        return;
    }
    let Some(report) = out
        .sources
        .iter_mut()
        .find(|report| report.source == Source::Faers)
    else {
        return;
    };
    if query.drug_role() != AdverseEventDrugRole::Suspect {
        // Halving needs no guess at report sizes; a page of one report cannot shrink further.
        let fewer = query.limit() / 2;
        if fewer == 0 {
            report.guide(format!(
                "{WHOLE} This page holds one report, and that report alone is over the limit."
            ));
            return;
        }
        report.guide(format!("{WHOLE} Ask for fewer reports with --limit."));
        if let Some(smaller) =
            next::checked(query.with_limit(fewer), Source::Faers, &mut out.problems)
        {
            out.next.push(next::Step::run(
                StepKind::Configure,
                &[Source::Faers],
                Request::SearchAdverseEvent(smaller),
                false,
            ));
        }
        return;
    }
    report.guide(format!(
        "{WHOLE} The suspect-role check reads up to {} candidate reports in one reply, so it \
         cannot run here. A search with --drug-role any can still run, but it also counts \
         reports where the drug was not a suspect; a narrower receipt-date window may also fit \
         under the limit.",
        biomcp_types::SEARCH_PAGE_MAX
    ));
    if let Some(any) = next::checked(query.in_any_role(), Source::Faers, &mut out.problems) {
        out.next.push(next::Step::run(
            StepKind::Configure,
            &[Source::Faers],
            Request::SearchAdverseEvent(any),
            false,
        ));
    }
}
