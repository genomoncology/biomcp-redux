//! One read-time study policy for catalog cards, saved pages and cohort observations.
use crate::{Ctx, Outcome};
use biomcp_adapters::cbioportal::{commercial_read, commercial_restriction};
use biomcp_types::{Reason, Source, SourceNotice, SourceStatus};

pub(super) fn excluded(cx: &Ctx<'_>, id: &str) -> bool {
    flagged(cx, id) || unread(cx, id)
}

fn flagged(cx: &Ctx<'_>, id: &str) -> bool {
    cx.fetch.commercial_studies_only() && commercial_restriction(id).is_some()
}

/// Nobody has read the study's terms, or cBioPortal has no such study: the caller has to know
/// that the study exists before it says that the study is held back.
pub(crate) fn unread(cx: &Ctx<'_>, id: &str) -> bool {
    cx.fetch.commercial_studies_only() && !commercial_read(id)
}

pub(super) fn notice(out: &mut Outcome, ids: &[&str], skipped: bool) {
    if ids.is_empty() {
        return;
    }
    let status = if skipped {
        SourceStatus::Skipped(Some(Reason::Disabled))
    } else {
        SourceStatus::Ok
    };
    let mut source = biomcp_adapters::registry::outcome(Source::Cbioportal, status);
    for id in ids {
        let reason = commercial_restriction(id).map_or_else(
            || {
                format!(
                    "nobody has checked its terms of use yet. See https://www.cbioportal.org/study/summary?id={id}"
                )
            },
            str::to_owned,
        );
        source.notices.push(SourceNotice::RequestGuidance {
            data_date: None,
            message: format!("Study {id} was left out in restricted mode: {reason}").into(),
            retry_after_seconds: None,
        });
    }
    out.sources.push(source);
}

/// Withhold every section and recurrence page of a flagged study before source access.
/// Policy omission is the whole answer, so the reply is complete and carries the notice.
pub(crate) fn blocked(cx: &Ctx<'_>, id: &str, out: &mut Outcome) -> bool {
    if !flagged(cx, id) {
        return false;
    }
    withhold(id, out);
    true
}

/// Make an unanswered outcome say that the study was left out.
pub(crate) fn withhold(id: &str, out: &mut Outcome) {
    notice(out, &[id], true);
    crate::status::item(out, true, false, false);
}
