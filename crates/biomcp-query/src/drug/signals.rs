//! FDA potential safety signals by quarter, product, signal or follow-up text.
use super::fda_list;
use crate::{Action, Bundle, Ctx, Outcome, status};
use biomcp_adapters::fda_signals;
use biomcp_fetch::RequestError;
use biomcp_types::{DrugSafetySignalPage, DrugSearch, ReplyBody, Source, StepKind};

const SOURCE: Source = Source::FdaSafetySignals;
const CAUTION: &str = concat!(
    "The appearance of a drug or biological product on a quarterly report does not mean that FDA has concluded ",
    "that the drug or biological product has the listed risk or that FDA has identified a causal relationship ",
    "between the drug or biological product and the listed risk at the time the report is posted."
);

pub(crate) fn search(cx: &Ctx<'_>, q: &DrugSearch) -> Outcome {
    let mut out = status::empty(DrugSafetySignalPage::into_reply(q.clone(), None));
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    let leg = cx.fetch.leg(&fda_signals::SPEC, deadline).fresh(cx.fresh);
    let result = fda_signals::read(&leg, q.query().map(biodata::Text::as_str));
    let mut report = leg.finish();
    let mut unpublished = None;
    let mut needs_sync = false;
    let mut archive_unchecked = None;
    let error = match result {
        Ok(found) => {
            out.include_refusals(found.refusals);
            out.problems.extend(found.problems);
            let needle = q
                .query()
                .filter(|_| !found.quarter_only)
                .map(|text| text.as_str().to_lowercase());
            let matching = found
                .items
                .into_iter()
                .filter(|row| matches(needle.as_deref(), row));
            let items = fda_list::page(cx, q, matching, &mut out);
            needs_sync = !found.unread.is_empty() || found.index_error.is_some();
            unpublished = found.unpublished.filter(|_| found.unmapped_quarters == 0);
            archive_unchecked = found.archive_unchecked;
            if unpublished.is_some() {
                report.stale = false;
                report.failures.clear();
            } else {
                report.stale |= needs_sync
                    || found.index_error.is_some()
                    || found.quarter_only && found.seed_date.is_some();
                if let Some(RequestError::Source(error)) = found.index_error {
                    report.failures.push(error);
                }
            }
            out.body = DrugSafetySignalPage {
                total: out.page.as_ref().map_or(0, |page| page.total),
                seed_date: found.seed_date,
                unread_quarters: found.unread.len() as u32 + found.unmapped_quarters,
                unread_quarter_ids: found
                    .unread
                    .into_iter()
                    .map(String::into_boxed_str)
                    .collect(),
                caution: CAUTION.into(),
                items,
            }
            .with_query(q.clone());
            None
        }
        Err(error) => Some(error),
    };
    fda_list::source(SOURCE, &mut out, report, error);
    if let Some(source) = out.sources.last_mut() {
        if let Some(quarter) = unpublished {
            source.guide(format!(
                "FDA has not yet published a safety-signal report for {quarter}."
            ));
        } else if needs_sync && let Some(bundle) = Bundle::named(fda_signals::NAME) {
            if let Some(quarter) = archive_unchecked {
                source.guide(format!(
                    "FDA's live archive was not checked for {quarter}. Run biomcp sync fda-safety-signals from the command line to refresh the archive."
                ));
            } else {
                source.guide("Run biomcp sync fda-safety-signals from the command line to read the listed unread quarters.");
            }
            out.next.insert(
                0,
                crate::next::Step::new(StepKind::Sync, &[SOURCE], Action::Sync { bundle }),
            );
        }
    }
    command.finish(deadline.remaining());
    out
}

fn matches(needle: Option<&str>, row: &biomcp_types::DrugSafetySignal) -> bool {
    fda_list::matches(
        needle,
        &[
            row.product.as_str(),
            row.signal.as_str(),
            &row.additional_information,
        ],
    )
}
