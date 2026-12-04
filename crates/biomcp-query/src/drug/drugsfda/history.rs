//! Run one bounded Drugs@FDA label-history query and offer a continuation when needed.
use super::history_read::{MOST_READS, Opened, Search};
use super::history_reply::reply;
use super::history_search::{Path, search};
use super::history_timeline::timeline;
use crate::{Ctx, Outcome, status};
use biomcp_adapters::drugsfda as source;
use biomcp_fetch::{Leg, RequestError};
use biomcp_types::{
    DrugGet, DrugLabelHistory, LabelHistorySection, ReplyBody, Request, Source, StepKind,
};
use std::collections::BTreeMap;

/// Answer one label-history get for the application in `row`.
pub(super) fn select(
    cx: &Ctx<'_>,
    query: &DrugGet,
    row: &source::Application,
    deadline: biomcp_fetch::Deadline<'_>,
    out: &mut Outcome,
) -> Result<(), RequestError> {
    let (finds, every, section) = query.label_history();
    let section = section.unwrap_or(LabelHistorySection::BoxedWarning);
    let (mut versions, coverage_gap) = timeline(cx, row, deadline, out)?;
    if section == LabelHistorySection::BoxedWarning {
        super::history_timeline::readable_boxed_warning(&mut versions)?;
    }
    let window = query.decision_window();
    let inside = |version: &super::history_timeline::Version| {
        biomcp_types::in_decision_window(version.approved, window)
    };
    let omitted_earlier = versions.first().is_some_and(|first| !inside(first));
    versions.retain(inside);
    let limit = query
        .section_limit()
        .map(|limit| (limit as usize).min(MOST_READS));
    let leg = cx.fetch.leg(&source::DOCUMENTS, deadline).fresh(cx.fresh);
    let mut found = Search {
        leg: &leg,
        versions: &versions,
        finds,
        section,
        opened: BTreeMap::new(),
        stopped: false,
        pdf_busy: false,
        coverage_gap,
        limit: limit.unwrap_or(MOST_READS),
        windowed: window.0.is_some() || window.1.is_some(),
        omitted_earlier,
    };
    let path = if every || limit.is_some() || found.windowed {
        let from = query.section_offset().unwrap_or(0) as usize;
        found.in_order(from);
        Path::Every(from)
    } else {
        search(&mut found)
    };
    let (mut body, consistent, unbounded_older) = reply(&found, row, section, path)?;
    if found.pdf_busy {
        body.answer = text(
            "BioMCP could not finish the label history because the hosted PDF reader was busy. Retry shortly.",
        )?;
        body.method = text(&format!("{} PDF reader busy.", body.method.as_str()))?;
        body.first = None;
        body.before = None;
        body.on_or_before = false;
    }
    let open = coverage_gap
        || !consistent
        || found.stopped
        || (body.first.is_none() && body.not_opened > 0)
        || body.on_or_before;
    let unread = open || found.opened.values().any(Opened::gap);
    // Labels after the first match cannot move it earlier, so a page of them would not help.
    let resume = if found.pdf_busy || unbounded_older {
        None
    } else {
        resume(&found, path)
    };
    drop(found);
    merge(leg, out);
    if open && body.not_opened > 0 {
        status::missing(out, text("/result/not_opened")?, Source::Drugsfda, None);
    }
    if let Some(from) = resume.filter(|from| open && *from < versions.len()) {
        let request = query.every_version_from(from as u32);
        if let Some(request) = crate::next::checked(request, Source::Drugsfda, &mut out.problems) {
            out.next.push(crate::next::Step::run(
                StepKind::Page,
                &[Source::Drugsfda],
                Request::GetDrug(request),
                cx.fresh,
            ));
        }
    }
    if unbounded_older && section == LabelHistorySection::BoxedWarning {
        warnings_step(cx, query, out)?;
    }
    status::item(out, true, false, unread);
    out.body = body.with_query(query.clone());
    Ok(())
}

/// When an older label's boxed warning could not be read, its warnings and precautions, which
/// expand each boxed topic in plain text, can still date the text.
fn warnings_step(cx: &Ctx<'_>, query: &DrugGet, out: &mut Outcome) -> Result<(), RequestError> {
    let request = query.history_in(text("warnings_and_precautions")?);
    if let Some(request) = crate::next::checked(request, Source::Drugsfda, &mut out.problems) {
        out.next.push(crate::next::Step::run(
            StepKind::Section,
            &[Source::Drugsfda],
            Request::GetDrug(request),
            cx.fresh,
        ));
    }
    Ok(())
}

/// An ordered page continues after its last read. A search resumes at the oldest unopened label.
fn resume(search: &Search<'_, '_>, path: Path) -> Option<usize> {
    match path {
        Path::Every(_) => search.opened.keys().next_back().map(|at| at + 1),
        _ => (0..search.versions.len()).find(|at| search.get(*at).is_none()),
    }
}

pub(super) fn text(value: &str) -> Result<biodata::Text, RequestError> {
    biodata::Text::from_source(value)
        .map_err(|_| biomcp_fetch::bad_reply(Source::Drugsfda, Some(200)))
}

/// Fold the document reads' report into the Drugs@FDA source row.
fn merge(leg: Leg<'_>, out: &mut Outcome) {
    let report = status::source(Source::Drugsfda, leg.finish(), None);
    if let Some(row) = out
        .sources
        .iter_mut()
        .find(|s| s.source == Source::Drugsfda)
    {
        row.notices.extend(report.notices);
    }
}

/// An empty label-history reply for a get that found no application.
pub(super) fn empty(query: &DrugGet) -> Outcome {
    super::empty(DrugLabelHistory::into_reply(query.clone(), None))
}
