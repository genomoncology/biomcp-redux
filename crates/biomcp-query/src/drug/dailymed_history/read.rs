//! Read and search archived DailyMed SPL version zips within the shared per-call read bound.
use super::super::drugsfda::{
    self,
    history_read::{Stop, check_budget, is_gap},
    history_search::{HistorySearch, Path, in_order, resume, search},
    history_settle::SettleTimeline,
    label_text,
};
use super::{list, reply, text};
use crate::{Ctx, Outcome, status};
use biodata::{DrugId, PartialDate, PublisherDate, Text};
use biomcp_adapters::{dailymed, openfda_label};
use biomcp_fetch::{Deadline, Leg, RequestError};
use biomcp_types::{
    DrugGet, DrugHeader, LabelHistorySection, LabelVersionState as State, ReplyBody, Source,
};
use std::collections::BTreeMap;

/// Normalized DailyMed version timeline ready for bounded `--find` searching.
pub(super) struct SetHistory<'a> {
    pub(super) identity: DrugHeader,
    pub(super) set_id: &'a DrugId,
    pub(super) versions: Vec<Version>,
    pub(super) truncated: bool,
}

/// Run a bounded `--find` search across one DailyMed SPL set's archived versions.
pub(super) fn search_versions(
    cx: &Ctx<'_>,
    query: &DrugGet,
    mut set: SetHistory<'_>,
    deadline: Deadline<'_>,
    out: &mut Outcome,
) -> Result<(), RequestError> {
    let (finds, every, requested) = query.label_history();
    let targets: Vec<LabelHistorySection> = if requested.is_empty() {
        LabelHistorySection::ALL.to_vec()
    } else {
        requested
    };
    let Some(earliest) = set.versions.first().map(|v| (v.number, v.published)) else {
        return list::list_versions(cx, query, set.identity, set.versions, set.truncated, out);
    };
    let window = query.decision_window();
    let windowed = window.0.is_some() || window.1.is_some();
    let (omitted_earlier, omitted, total_before_window) = filter_window(&mut set.versions, window);
    let leg = cx
        .fetch
        .leg(&dailymed::LABEL_SPEC, deadline)
        .fresh(cx.fresh);
    let mut found = Search {
        leg: &leg,
        set_id: set.set_id,
        versions: &set.versions,
        finds,
        sections: &targets,
        opened: BTreeMap::new(),
        stopped: false,
        why: None,
        truncated: set.truncated,
        limit: drugsfda::reads(query),
        windowed,
        omitted_earlier,
        earliest,
    };
    let path = if every || query.section_offset().is_some() || found.windowed {
        let from = query.section_offset().unwrap_or(0) as usize;
        in_order(&mut found, from);
        Path::Every(from)
    } else {
        search(&mut found)
    };
    let (body, meta) = reply::reply(&found, set.identity, path)?;
    let open = set.truncated
        || !meta.consistent
        || found.stopped
        || (body.first.is_none() && body.not_opened > 0)
        || meta.incomplete_before;
    let unread = open || found.opened.values().any(Opened::gap);
    let next_from = resume(&found, path);
    let mut notices = drugsfda::bound_notices(
        query.asked_section_limit(),
        &found,
        body.not_opened,
        found.why,
        "label versions",
    );
    if let Some(notice) = drugsfda::window_omission_notice(window, &omitted, total_before_window) {
        notices.push(notice);
    }
    drop(found);
    merge(leg, out, notices);
    if open && body.not_opened > 0 {
        status::missing(out, text("/result/not_opened")?, Source::Dailymed, None);
    }
    if let Some(from) = next_from.filter(|from| open && *from < set.versions.len()) {
        drugsfda::push_page_step(cx, query, from, Source::Dailymed, out);
    }
    status::item(out, true, false, unread);
    out.body = body.with_query(query.clone());
    Ok(())
}

fn filter_window(
    versions: &mut Vec<Version>,
    window: (Option<PartialDate>, Option<PartialDate>),
) -> (bool, Vec<String>, usize) {
    let windowed = window.0.is_some() || window.1.is_some();
    let inside = |v: &Version| biomcp_types::in_decision_window(Some(v.published), window);
    let omitted_earlier = versions.first().is_some_and(|first| !inside(first));
    let total = versions.len();
    let omitted = if windowed {
        versions
            .iter()
            .filter(|v| !inside(v))
            .map(|v| format!("{} ({})", v.submission.as_str(), v.published))
            .collect()
    } else {
        Vec::new()
    };
    versions.retain(inside);
    (omitted_earlier, omitted, total)
}

fn merge(leg: Leg<'_>, out: &mut Outcome, notices: Vec<String>) {
    let report = status::source(Source::Dailymed, leg.finish(), None);
    if let Some(row) = out
        .sources
        .iter_mut()
        .find(|s| s.source == Source::Dailymed)
    {
        row.notices.extend(report.notices);
        for message in notices {
            row.guide(message);
        }
    }
}

/// One DailyMed SPL version in chronological order.
pub(super) struct Version {
    pub(super) number: u32,
    /// Whether DailyMed gives another version the same number.
    pub(super) shared: bool,
    pub(super) published: PartialDate,
    pub(super) submission: Text,
    pub(super) url: Text,
}

/// What reading one DailyMed SPL version found.
pub(super) struct Opened {
    pub(super) state: State,
    pub(super) revised: Option<PublisherDate>,
    pub(super) matched_section: Option<LabelHistorySection>,
    pub(super) heading: Option<String>,
    pub(super) sentences: Vec<String>,
}

impl Opened {
    pub(super) fn state(state: State, revised: Option<PublisherDate>) -> Self {
        Self {
            state,
            revised,
            matched_section: None,
            heading: None,
            sentences: Vec::new(),
        }
    }

    /// Unread, so it may hide the change.
    pub(super) fn gap(&self) -> bool {
        is_gap(self.state)
    }
}

pub(super) struct Search<'a, 'b> {
    pub(super) leg: &'a Leg<'b>,
    pub(super) set_id: &'a DrugId,
    pub(super) versions: &'a [Version],
    pub(super) finds: &'a [Text],
    pub(super) sections: &'a [LabelHistorySection],
    pub(super) opened: BTreeMap<usize, Opened>,
    pub(super) stopped: bool,
    pub(super) why: Option<Stop>,
    pub(super) truncated: bool,
    pub(super) limit: usize,
    pub(super) windowed: bool,
    pub(super) omitted_earlier: bool,
    pub(super) earliest: (u32, PartialDate),
}

impl Search<'_, '_> {
    /// Open version `at` once; false when the shared read bound or time limit is spent.
    pub(super) fn open(&mut self, at: usize) -> bool {
        if self.opened.contains_key(&at) {
            return true;
        }
        let Some(version) = self.versions.get(at) else {
            return false;
        };
        let spent = check_budget(self.opened.len(), self.limit, self.leg.remaining());
        if spent.is_some() {
            self.stopped = true;
            self.why = self.why.or(spent);
            return false;
        }
        let opened = if version.shared {
            Opened::state(State::NotFetched, None)
        } else {
            match dailymed::spl_version(self.leg, self.set_id, version.number) {
                Ok(spl) => self.searched(&spl.record),
                Err(state) => Opened::state(state, None),
            }
        };
        self.opened.insert(at, opened);
        true
    }

    pub(super) fn get(&self, at: usize) -> Option<&Opened> {
        self.opened.get(&at)
    }

    fn searched(&self, record: &openfda_label::Record) -> Opened {
        let revised = record.effective_time().cloned();
        if !record.has_prescribing_sections() {
            return Opened::state(State::SectionNotBounded, revised);
        }
        let multi = self.sections.len() > 1;
        let mut saw_section = false;
        for &section in self.sections {
            let Some(found) = search_section(record, section, self.finds) else {
                continue;
            };
            saw_section = true;
            if let Some((heading, sentences)) = found {
                return Opened {
                    state: State::Match,
                    revised,
                    matched_section: multi.then_some(section),
                    heading,
                    sentences,
                };
            }
        }
        let state = if saw_section {
            State::NoMatch
        } else {
            State::SectionAbsent
        };
        Opened::state(state, revised)
    }
}

impl HistorySearch for Search<'_, '_> {
    fn len(&self) -> usize {
        self.versions.len()
    }

    fn limit(&self) -> usize {
        self.limit
    }

    fn opened_count(&self) -> usize {
        self.opened.len()
    }

    fn open(&mut self, at: usize) -> bool {
        Self::open(self, at)
    }

    fn state(&self, at: usize) -> Option<State> {
        self.opened.get(&at).map(|o| o.state)
    }

    fn reverse_when_removed(&self) -> bool {
        true
    }
}

impl SettleTimeline for Search<'_, '_> {
    fn len(&self) -> usize {
        self.versions.len()
    }

    fn state(&self, at: usize) -> Option<State> {
        self.opened.get(&at).map(|o| o.state)
    }

    fn has_date(&self, at: usize) -> bool {
        self.versions.get(at).is_some()
    }

    fn label_url(&self, at: usize) -> Option<&Text> {
        self.versions.get(at).map(|v| &v.url)
    }

    fn has_coverage_gap(&self) -> bool {
        self.truncated
    }

    fn omitted_earlier(&self) -> bool {
        self.omitted_earlier
    }
}

/// Search one prescribing section inside a parsed SPL record. Returns `None` when the label has
/// no such section, `Some(None)` when present without a match, and `Some(Some((heading, sentences)))`
/// on the first match.
fn search_section(
    record: &openfda_label::Record,
    target: LabelHistorySection,
    finds: &[Text],
) -> Option<Option<(Option<String>, Vec<String>)>> {
    let fields: &[&str] = match target {
        LabelHistorySection::WarningsAndCautions => {
            if record.section_parts("warnings_and_cautions").is_some() {
                &["warnings_and_cautions"]
            } else {
                &["warnings", "precautions"]
            }
        }
        LabelHistorySection::BoxedWarning => &["boxed_warning"],
        LabelHistorySection::IndicationsAndUsage => &["indications_and_usage"],
        LabelHistorySection::DosageFormsAndStrengths => &["dosage_forms_and_strengths"],
        LabelHistorySection::Contraindications => &["contraindications"],
        LabelHistorySection::AdverseReactions => &["adverse_reactions"],
        LabelHistorySection::DrugInteractions => &["drug_interactions"],
        LabelHistorySection::UseInSpecificPopulations => &["use_in_specific_populations"],
    };
    let mut present = false;
    for &field in fields {
        let Some(parts) = record.section_parts(field) else {
            continue;
        };
        present = true;
        for (part_idx, part) in parts.iter().enumerate() {
            let hits = label_text::spl_hits(part, finds);
            let Some(&first_char) = hits.first() else {
                continue;
            };
            let byte_offset = part.char_indices().nth(first_char).map(|(b, _)| b);
            let heading = byte_offset.and_then(|b| record.subheading_at(field, part_idx, b));
            let sentences = label_text::spl_sentences(part, &hits);
            return Some(Some((heading, sentences)));
        }
    }
    present.then_some(None)
}
