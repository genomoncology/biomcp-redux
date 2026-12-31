//! List DailyMed SPL label versions newest first without downloading version zip files.
use super::super::drugsfda;
use super::read::Version;
use super::text;
use crate::{Ctx, Outcome, status};
use biodata::{DrugId, PartialDate, Text};
use biomcp_fetch::RequestError;
use biomcp_types::{
    DrugGet, DrugHeader, DrugLabelHistory, LabelHistorySection, LabelHistorySource,
    LabelVersionSummary, PageInfo, ReplyBody, Request, Source, StepKind,
};

/// Default page size when listing DailyMed versions without opening label zips.
const DEFAULT_LIST_LIMIT: usize = 50;

type VersionSpan = (
    Option<(Text, Option<biodata::PublisherDate>)>,
    Option<(Text, Option<biodata::PublisherDate>)>,
);

pub(super) fn list_versions(
    cx: &Ctx<'_>,
    query: &DrugGet,
    identity: DrugHeader,
    versions: Vec<Version>,
    truncated: bool,
    out: &mut Outcome,
) -> Result<(), RequestError> {
    let requested = query.label_history().2;
    let single = match requested.as_slice() {
        [only] => Some(*only),
        _ => None,
    };
    let earliest = versions.first().map(|v| (v.number, v.published));
    let mut entries = summary_entries(&identity.id, versions)?;
    let window = query.decision_window();
    let windowed = window.0.is_some() || window.1.is_some();
    if let Some(notice) = filter_list_window(&mut entries, window)
        && let Some(dm) = out
            .sources
            .iter_mut()
            .find(|row| row.source == Source::Dailymed)
    {
        dm.guide(notice);
    }
    let total = entries.len();
    let span = (
        entries.first().map(|e| (e.version.clone(), e.date.clone())),
        entries.last().map(|e| (e.version.clone(), e.date.clone())),
    );
    let page_entries = page_entries(cx, query, entries, out);
    if total > 0 {
        push_search_step(cx, query, &requested, out)?;
    }
    let answer = list_answer(
        (total, page_entries.len()),
        span,
        earliest,
        &requested,
        windowed,
    );
    let method = if windowed {
        "Listed DailyMed SPL history newest first within the decision window without opening label files."
    } else {
        "Listed DailyMed SPL history newest first without opening label files."
    };
    let body = DrugLabelHistory {
        identity,
        section: single,
        answer: text(&answer)?,
        method: text(method)?,
        versions: total as u32,
        first: None,
        before: None,
        on_or_before: false,
        not_opened: 0,
        stopped: false,
        read: Box::default(),
        history: page_entries,
        sections: if requested.len() > 1 {
            requested.into_boxed_slice()
        } else {
            Box::default()
        },
    };
    status::item(out, true, false, truncated);
    out.body = body.with_query(query.clone());
    Ok(())
}

fn summary_entries(
    set_id: &DrugId,
    versions: Vec<Version>,
) -> Result<Vec<LabelVersionSummary>, RequestError> {
    let doc_id = text(&set_id.to_string())?;
    Ok(versions
        .into_iter()
        .rev()
        .map(|v| LabelVersionSummary {
            source: LabelHistorySource::Dailymed,
            date: Some(v.published.into()),
            version: v.submission,
            change: None,
            document_id: Some(doc_id.clone()),
            url: Some(v.url),
        })
        .collect())
}

fn filter_list_window(
    entries: &mut Vec<LabelVersionSummary>,
    window: (Option<PartialDate>, Option<PartialDate>),
) -> Option<String> {
    if window.0.is_none() && window.1.is_none() {
        return None;
    }
    let total = entries.len();
    let mut omitted = Vec::new();
    entries.retain(|entry| {
        let date = entry.date.as_ref().and_then(biodata::PublisherDate::date);
        let keep = biomcp_types::in_decision_window(date, window);
        if !keep {
            omitted.push(match date {
                Some(d) => format!("{} ({d})", entry.version.as_str()),
                None => format!("{} (undated)", entry.version.as_str()),
            });
        }
        keep
    });
    drugsfda::window_omission_notice(window, &omitted, total)
}

fn push_search_step(
    cx: &Ctx<'_>,
    query: &DrugGet,
    requested_sections: &[LabelHistorySection],
    out: &mut Outcome,
) -> Result<(), RequestError> {
    let target = if requested_sections.is_empty() {
        <&str>::from(LabelHistorySection::WarningsAndCautions).to_owned()
    } else {
        requested_sections
            .iter()
            .map(|&section| <&str>::from(section))
            .collect::<Vec<_>>()
            .join(",")
    };
    let request = query.history_search(text(&target)?, text("<TEXT>")?);
    if let Some(request) = crate::next::checked(request, Source::Dailymed, &mut out.problems) {
        out.next.push(crate::next::Step::run(
            StepKind::Section,
            &[Source::Dailymed],
            Request::GetDrug(request),
            cx.fresh,
        ));
    }
    Ok(())
}

fn page_entries(
    cx: &Ctx<'_>,
    query: &DrugGet,
    entries: Vec<LabelVersionSummary>,
    out: &mut Outcome,
) -> Box<[LabelVersionSummary]> {
    let total = entries.len();
    let offset = query.section_offset().unwrap_or(0) as usize;
    let limit = query
        .section_limit()
        .map_or(DEFAULT_LIST_LIMIT, |n| n as usize);
    let page: Box<[LabelVersionSummary]> = entries.into_iter().skip(offset).take(limit).collect();
    let returned = page.len();
    if offset > 0 || returned < total || query.section_limit().is_some() {
        out.page = Some(PageInfo {
            offset: offset as u32,
            returned: returned as u32,
            total: total as u64,
            pool: None,
            truncated: None,
        });
        if offset + returned < total
            && let Some(request) = crate::next::checked(
                query.at_section_offset((offset + returned) as u32),
                Source::Dailymed,
                &mut out.problems,
            )
        {
            out.next.push(crate::next::Step::run(
                StepKind::Page,
                &[Source::Dailymed],
                Request::GetDrug(request),
                cx.fresh,
            ));
        }
    }
    page
}

fn list_answer(
    (total, returned): (usize, usize),
    (newest, oldest_shown): VersionSpan,
    earliest: Option<(u32, PartialDate)>,
    requested_sections: &[LabelHistorySection],
    windowed: bool,
) -> String {
    let reach = earliest
        .map(|(num, date)| {
            format!(
                " DailyMed history reaches back to SPL v{num} (published {date}), which is not FDA's first approval."
            )
        })
        .unwrap_or_default();
    if total == 0 {
        return if windowed {
            format!(
                "No DailyMed label versions are listed in the requested decision window.{reach}"
            )
        } else {
            "No DailyMed label versions are listed for this set.".into()
        };
    }
    let fmt_end = |end: &(Text, Option<biodata::PublisherDate>)| match end
        .1
        .as_ref()
        .and_then(biodata::PublisherDate::date)
    {
        Some(d) => format!("{}, published {d}", end.0.as_str()),
        None => end.0.as_str().to_owned(),
    };
    let range = match (newest.as_ref(), oldest_shown.as_ref()) {
        (Some(n), Some(o)) if n.0 == o.0 => format!(" ({})", fmt_end(n)),
        (Some(n), Some(o)) => format!(" ({}, back to {})", fmt_end(n), fmt_end(o)),
        _ => String::new(),
    };
    let noun = if total == 1 { "version" } else { "versions" };
    let head = if returned == total {
        format!(
            "Listed {total} DailyMed label {noun} newest first{range}; no label files were opened."
        )
    } else {
        format!(
            "Listed {returned} of {total} DailyMed label {noun} newest first{range}; no label files were opened."
        )
    };
    let tail = if requested_sections.is_empty() {
        " Add --find TEXT (with optional --label-section) to search inside the label wording."
            .into()
    } else {
        let names = requested_sections
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(", ");
        format!(" Add --find TEXT to search the wording of {names}.")
    };
    format!("{head}{reach}{tail}")
}
