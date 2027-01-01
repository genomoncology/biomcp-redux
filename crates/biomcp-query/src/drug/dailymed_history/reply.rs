//! Build the structured DailyMed label-history reply using the shared settle and wording helpers.
use super::super::drugsfda::{
    history_reply::{
        append_removed, build_match, method_line, named, no_match_counts, page_scope, scope_phrase,
        standard_page_answer,
    },
    history_search::Path,
    history_settle::{holds, settle},
};
use super::read::Search;
use super::text;
use biomcp_fetch::RequestError;
use biomcp_types::{
    DrugHeader, DrugLabelHistory, LabelHistorySection, LabelVersion, LabelVersionMatch,
    LabelVersionState as State,
};

pub(super) struct ReplyMeta {
    pub(super) consistent: bool,
    pub(super) incomplete_before: bool,
}

pub(super) fn reply(
    search: &Search<'_, '_>,
    identity: DrugHeader,
    path: Path,
) -> Result<(DrugLabelHistory, ReplyMeta), RequestError> {
    let settled = settle(search);
    let single = match search.sections {
        [only] => Some(*only),
        _ => None,
    };
    let mut body = DrugLabelHistory {
        identity,
        section: single,
        answer: text("BioMCP could not tell: the answer disagrees with the versions read.")?,
        method: text(&method(path, search))?,
        versions: search.versions.len() as u32,
        first: settled
            .first
            .map(|at| matched(search, at))
            .transpose()?
            .flatten(),
        before: settled.before.and_then(|at| version(search, at, true)),
        on_or_before: settled.on_or_before,
        not_opened: (search.versions.len() - search.opened.len()) as u32,
        stopped: search.stopped,
        read: search
            .opened
            .keys()
            .filter_map(|&at| version(search, at, false))
            .collect(),
        history: Box::default(),
        sections: if single.is_none() {
            search.sections.into()
        } else {
            Box::default()
        },
    };
    let consistent = holds(search, &body);
    if consistent {
        let page = match path {
            Path::Every(from) if search.windowed || from != 0 || body.not_opened != 0 => {
                Some(page_scope(
                    search.versions.len(),
                    search.windowed,
                    from,
                    search.opened.keys().next_back().copied(),
                ))
            }
            _ => None,
        };
        body.answer = text(&page.map_or_else(
            || answer(search, &body, path, settled.first),
            |scope| {
                format!(
                    "{} {}",
                    standard_page_answer(&body, search.sections, &scope),
                    reach(search)
                )
            },
        ))?;
    } else {
        body.first = None;
        body.before = None;
        body.on_or_before = false;
    }
    let meta = ReplyMeta {
        consistent,
        incomplete_before: consistent && settled.incomplete_before,
    };
    Ok((body, meta))
}

fn version(search: &Search<'_, '_>, at: usize, link: bool) -> Option<LabelVersion> {
    let v = search.versions.get(at)?;
    let opened = search.get(at)?;
    let state = opened.state;
    Some(LabelVersion {
        record: {
            let mut record = biodata::DrugLabelVersion::new(v.submission.clone());
            record.label = (link || !state.read()).then(|| v.url.clone());
            record
        },
        published: Some(v.published.into()),
        revised: opened.revised.clone(),
        state,
        unread_sections: Box::default(),
    })
}

fn matched(search: &Search<'_, '_>, at: usize) -> Result<Option<LabelVersionMatch>, RequestError> {
    let (Some(opened), Some(version)) = (search.get(at), version(search, at, true)) else {
        return Ok(None);
    };
    build_match(
        version,
        opened.matched_section,
        opened.heading.as_deref(),
        &opened.sentences,
        false,
        text,
    )
    .map(Some)
}

fn state_label(state: State) -> &'static str {
    match state {
        State::Match => "match",
        State::NoMatch => "no-match",
        State::SectionAbsent => "section-absent",
        State::NotPrescribingInformation => "not-prescribing-information",
        State::SectionNotBounded => "section-not-bounded",
        State::OlderFormat => "older-format",
        State::NoText => "no-text",
        State::TooLarge => "too-large",
        State::Garbled => "garbled",
        State::Partial => "partial",
        State::Damaged => "damaged",
        State::Unsupported => "unsupported",
        State::Refused => "refused",
        State::NotFetched => "not-fetched",
        State::PrivateUse => "private-use",
    }
}

fn reach(search: &Search<'_, '_>) -> String {
    let (num, date) = search.earliest;
    format!(
        "DailyMed history reaches back to SPL v{num} (published {date}), which is not FDA's first approval."
    )
}

fn range_phrase(search: &Search<'_, '_>) -> String {
    match (search.versions.first(), search.versions.last()) {
        (Some(first), Some(_)) if search.versions.len() == 1 => {
            format!(
                "DailyMed {} (published {})",
                first.submission, first.published
            )
        }
        (Some(first), Some(last)) => format!(
            "DailyMed versions between {} (published {}) and {} (published {})",
            first.submission, first.published, last.submission, last.published
        ),
        _ => "DailyMed versions".to_owned(),
    }
}

fn answer(
    search: &Search<'_, '_>,
    body: &DrugLabelHistory,
    path: Path,
    first_index: Option<usize>,
) -> String {
    let Some(first) = &body.first else {
        return no_match_answer(search, body);
    };
    let section = body
        .section
        .or(first.section)
        .unwrap_or(LabelHistorySection::WarningsAndCautions);
    let name = named(&first.version);
    let unread_older: Vec<String> = body
        .read
        .iter()
        .take_while(|v| v.state != State::Match)
        .filter(|v| !v.state.read())
        .map(|v| format!("{} ({})", named(v), state_label(v.state)))
        .collect();
    let mut said = if body.on_or_before {
        let mut detail = format!("Text in {section} on or before {name}");
        if !unread_older.is_empty() {
            detail.push_str(&format!("; could not read {}", unread_older.join(", ")));
        }
        if let Some(before) = &body.before {
            detail.push_str(&format!("; {} lacks it", named(before)));
        }
        if body.not_opened > 0 {
            detail.push_str(", and older versions remain unchecked");
        }
        if search.truncated {
            detail.push_str(", and DailyMed lists additional versions beyond this page");
        }
        detail.push('.');
        detail
    } else if let Some(before) = &body.before {
        format!(
            "First found in the {section} section of {name}. {} lacks it.",
            named(before)
        )
    } else if first_index != Some(0) {
        // Every earlier version was read, and none has a section that was searched.
        format!(
            "First found in the {section} section of {name}. No earlier version has {}.",
            match search.sections {
                [_] => "that section",
                _ => "any of the sections searched",
            }
        )
    } else if body.read.iter().filter(|v| v.state.read()).count() == search.versions.len() {
        format!("Present from DailyMed's earliest version in {section}: {name}.")
    } else {
        format!(
            "In {section} of DailyMed's earliest version, {name}. Not every later version was read, so one may lack it."
        )
    };
    append_removed(&mut said, body, path);
    said.push(' ');
    said.push_str(&reach(search));
    said
}

fn no_match_answer(search: &Search<'_, '_>, body: &DrugLabelHistory) -> String {
    let (count, read, unread, usable) = no_match_counts(body);
    let area = body.section.map_or_else(
        || scope_phrase(search.sections),
        |section| format!("its {section} section"),
    );
    let head = if count == 0 {
        "No DailyMed label versions fall in the requested decision window.".to_owned()
    } else if !usable {
        format!(
            "BioMCP could not tell: no DailyMed label version could be read for {area}; \
             {unread} of {count} versions could not be read or were not opened."
        )
    } else if unread == 0 && !search.truncated {
        format!("None of the {count} DailyMed label versions has the text in {area}.")
    } else {
        format!(
            "BioMCP could not tell: none of the {read} DailyMed label versions read has the text \
             in {area}, but {unread} of {count} could not be read or were not opened, so it may \
             be in one of them."
        )
    };
    format!("{head} {}", reach(search))
}

fn method(path: Path, search: &Search<'_, '_>) -> String {
    let count = search.versions.len();
    let read = search.opened.len();
    let span = range_phrase(search);
    let strategy = match path {
        Path::Present | Path::Absent if count == 1 => format!("Read {span}."),
        Path::Halved(false) => format!("Halved and sampled earlier {span}."),
        Path::Halved(true) => {
            format!("Halved, sampled earlier {span} and halved toward an earlier match.")
        }
        Path::Present => format!("Read both ends of {span}."),
        Path::Absent => format!("Read both ends and sampled across {span}."),
        Path::Returned => {
            format!("Read both ends, sampled across {span} and halved toward a match.")
        }
        Path::Removed => format!("Read both ends of {span}, then back from newest."),
        Path::Every(from) => format!(
            "Read {span} in order: {}.",
            page_scope(
                count,
                search.windowed,
                from,
                search.opened.keys().next_back().copied(),
            )
        ),
        Path::Unreadable => format!("Looked for readable labels in {span}."),
    };
    method_line(&strategy, read, count, search.limit, path)
}
