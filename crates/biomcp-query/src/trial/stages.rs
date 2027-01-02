//! Stage assembly, split retry steps for timed-out common drugs, and page cutting under 18,000
//! characters.
use crate::{Outcome, next::Step, sized_page::characters, status};
use biomcp_adapters::ctgov::{DrugStages, UnreadGroup};
use biomcp_types::{
    ReplyData, Request, Source, SourceOutcome, StepKind, TrialDrugStage, TrialDrugStages,
    TrialSearch,
};

const ATTRIBUTION: &str = "ClinicalTrials.gov; stages from registered trial arms; \
    registered sponsor may differ from drug owner";

const CODES_NOTE: &str = "A code can stand for two drugs. A row with named_only_by rests only on \
    trials that give its code, so check that they test your drug. trials_only_by_code counts \
    trials left out: they give only the code, and none of their sponsors has a trial that names the \
    drug.";

/// Attach the whole stage list and split retry steps before `page` cuts under 18,000 characters.
pub(super) fn apply(
    found: DrugStages,
    searched: &TrialSearch,
    source: &mut SourceOutcome,
    outcome: &mut Outcome,
) {
    for (report, error) in found.radiation_checks {
        let missing = report.stale || error.is_some();
        let check = status::source(Source::Ncit, report, error);
        if let Some(nci) = outcome
            .sources
            .iter_mut()
            .find(|s| s.source == Source::Ncit)
        {
            status::retain_source_state(nci, &check);
            if error.is_some() {
                nci.guide(
                    "NCI Thesaurus could not verify whether a drug was a radiopharmaceutical. \
                     BioMCP counted it as given alongside radiation.",
                );
            }
        }
        if missing {
            status::unread(outcome, biodata::text!("/result/drug_stages"), Source::Ncit);
        }
    }
    super::condition::empty_exact(searched, Some(found.matched), source);
    if found.unread.is_some() || !found.unread_drugs.is_empty() {
        let missing = found.matched.saturating_sub(found.read);
        let drugs = found.unread_drugs.join(", ");
        source.guide(format!(
            "ClinicalTrials.gov did not return every page of this search. Trials read: {} of {}; \
             trials missing: {missing}; drugs affected: {drugs}.",
            found.read, found.matched
        ));
    }
    source.count = Some(found.matched);
    source.retrieved_count = Some(u32::try_from(found.read).unwrap_or(u32::MAX));
    let retries = build_retry_steps(searched, &found.unread_groups);
    for step in retries.into_iter().rev() {
        outcome.next.insert(0, step);
    }
    let forms = found.rows.iter().flat_map(|row| &row.other_forms);
    let forms: Result<Vec<_>, _> = forms
        .take(20)
        .map(|form| biodata::Text::new(&form.name))
        .collect();
    if let Ok(forms) = forms
        && !forms.is_empty()
    {
        let next = searched.first_page().with_drug_stages(forms.into());
        let sources = [searched.source().source()];
        let next = Request::SearchTrial(next);
        let step = Step::run(StepKind::Disambiguate, &sources, next, false);
        outcome.next.push(step);
        source.guide(
            "The salts and esters in other_forms are linked to the drug asked for by one source \
             only, or a source could not be read, so their trials aren't counted with it; see \
             next.",
        );
        status::item(outcome, true, false, true);
    }
    if let ReplyData::TrialPage {
        body: Some(body), ..
    } = &mut outcome.body
    {
        body.drug_stages = Some(TrialDrugStages {
            page: String::new(),
            trials_matched: found.matched,
            trials_read: found.read,
            unread_drugs: found.unread_drugs.into(),
            codes_note: None,
            items: found.rows.into(),
        });
        body.attribution = ATTRIBUTION.into();
    }
}

/// Maximum follow-up calls emitted by `next::finish`.
const MAX_RETRY_STEPS: usize = 5;

/// Build runnable `next` calls for unfinished groups only, splitting timed-out groups into calls
/// small enough to finish within the registry deadline given the known trial counts while keeping
/// every unfinished drug inside `next`'s five-step cap.
fn build_retry_steps(searched: &TrialSearch, groups: &[UnreadGroup]) -> Vec<Step> {
    let first = searched.first_page();
    let entries = searched.drug_stages();
    let sources = [searched.source().source()];
    let mut steps = Vec::new();
    let any_timeout = groups.iter().any(|g| g.timed_out);
    if groups.len() > 1 && any_timeout {
        let subset: Vec<_> = groups
            .iter()
            .flat_map(|g| g.drug_indices.iter())
            .filter_map(|&idx| entries.get(idx).cloned())
            .collect();
        if subset.len() > 1 {
            let matched: u64 = groups.iter().map(|g| g.matched).sum();
            let read: u64 = groups.iter().map(|g| g.read).sum();
            let budget = (read / 2).max(1000);
            let parts =
                (matched.div_ceil(budget) as usize).clamp(2, subset.len().min(MAX_RETRY_STEPS));
            for chunk in split_even(&subset, parts) {
                let next = first.with_drug_stages(chunk.into());
                steps.push(Step::run(
                    StepKind::Restart,
                    &sources,
                    Request::SearchTrial(next),
                    false,
                ));
            }
            return steps;
        }
    }
    for ug in groups {
        let subset: Vec<_> = ug
            .drug_indices
            .iter()
            .filter_map(|&idx| entries.get(idx).cloned())
            .collect();
        if subset.is_empty() {
            continue;
        }
        if ug.timed_out && subset.len() > 1 {
            let budget = (ug.read / 2).max(1000);
            let parts =
                (ug.matched.div_ceil(budget) as usize).clamp(2, subset.len().min(MAX_RETRY_STEPS));
            for chunk in split_even(&subset, parts) {
                let next = first.with_drug_stages(chunk.into());
                steps.push(Step::run(
                    StepKind::Restart,
                    &sources,
                    Request::SearchTrial(next),
                    false,
                ));
            }
        } else {
            let next = first.with_drug_stages(subset.into());
            steps.push(Step::run(
                StepKind::Restart,
                &sources,
                Request::SearchTrial(next),
                false,
            ));
        }
    }
    steps
}

fn split_even<T: Clone>(items: &[T], parts: usize) -> Vec<Vec<T>> {
    let parts = parts.clamp(1, items.len().max(1));
    let base = items.len() / parts;
    let rem = items.len() % parts;
    let mut out = Vec::with_capacity(parts);
    let mut offset = 0;
    for i in 0..parts {
        let size = base + usize::from(i < rem);
        if let Some(slice) = items.get(offset..offset + size) {
            out.push(slice.to_vec());
        }
        offset += size;
    }
    out
}

/// Cut the page that the caller's token opens, and say in its first words where it stands.
pub(super) fn page(query: &TrialSearch, outcome: &mut Outcome) {
    let existing_next_chars: usize = outcome
        .next
        .iter()
        .map(|s| match &s.1 {
            crate::Action::Run { request, .. } => characters(request) + 40,
            _ => 80,
        })
        .sum();
    let frame = characters(&outcome.sources)
        + characters(&outcome.problems)
        + characters(&query.first_page())
        + existing_next_chars.max(characters(&query.first_page()));
    let ReplyData::TrialPage {
        body: Some(body), ..
    } = &mut outcome.body
    else {
        return;
    };
    let frame = frame + characters(&body.condition_resolution);
    let Some(stages) = &mut body.drug_stages else {
        return;
    };
    let frame = frame + characters(&stages.unread_drugs) + characters(&codes_note(&stages.items));
    let rows = std::mem::take(&mut stages.items).into_vec();
    let missing = stages.trials_matched.saturating_sub(stages.trials_read);
    let partial = missing > 0 || !stages.unread_drugs.is_empty();
    let Some(page) = crate::sized_page::cut(
        rows,
        |row: &TrialDrugStage| Some(row.name.as_ref()),
        (frame, "no drugs requested"),
        (
            query.drug_list_limit(),
            query.next_page().filter(|_| !partial),
        ),
        (query.source().source(), &mut outcome.problems),
    ) else {
        return super::continuation::unavailable(query, outcome);
    };
    stages.codes_note = codes_note(&page.rows);
    stages.items = page.rows;
    let first = query.first_page();
    let next = if partial {
        let affected = stages.unread_drugs.join(", ");
        let advice = if outcome.next.len() > 1 {
            format!("run the {} smaller calls in next", outcome.next.len())
        } else {
            "ask again from the start".to_owned()
        };
        stages.page = format!(
            "partial: {} of {} trials not read (drugs affected: {affected}); {advice}; {} of {} \
             drugs shown",
            grouped(missing),
            grouped(stages.trials_matched),
            page.info.returned,
            page.info.total
        );
        outcome
            .next
            .is_empty()
            .then_some((StepKind::Restart, first))
    } else {
        stages.page = page.place;
        page.next
            .map(|token| (StepKind::Page, first.at_page(token, 0)))
    };
    outcome.page = Some(page.info);
    if let Some((kind, next)) = next {
        let sources = [query.source().source()];
        let step = Step::run(kind, &sources, Request::SearchTrial(next), false);
        outcome.next.insert(0, step);
    }
}

/// The sentence on codes, if one of these rows needs it.
fn codes_note(rows: &[TrialDrugStage]) -> Option<Box<str>> {
    let rests =
        |row: &TrialDrugStage| !row.named_only_by.is_empty() || row.trials_only_by_code.is_some();
    rows.iter().any(rests).then(|| CODES_NOTE.into())
}

fn grouped(count: u64) -> String {
    let digits = count.to_string();
    let mut out = String::new();
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}
