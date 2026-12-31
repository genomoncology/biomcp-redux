//! A list of drugs answers in place of trial rows, cut into pages that every app passes on whole.
use crate::{Outcome, next::Step, sized_page::characters};
use biomcp_adapters::ctgov::Drugs;
use biomcp_types::{
    ReplyData, Request, SourceOutcome, StepKind, TrialDrug, TrialDrugs, TrialSearch,
};

const ATTRIBUTION: &str = "ClinicalTrials.gov; drug names as registered; a row does not say that \
    the drug acts on the target";
/// Characters of the call for a target's drugs, without the target.
const TARGET_CALL: usize = 100;

/// The whole list, before `page` cuts it. Search notices and completeness belong to every view.
pub(super) fn apply(
    found: Drugs,
    searched: &TrialSearch,
    source: &mut SourceOutcome,
    outcome: &mut Outcome,
) {
    super::condition::empty_exact(searched, Some(found.matched), source);
    let missing = found.matched - found.read;
    if found.unread.is_some() {
        source.guide(format!(
            "ClinicalTrials.gov did not return every page of this search. The drugs come from {} \
             of {} matched trials; trials missing: {missing}.",
            found.read, found.matched
        ));
    }
    source.count = Some(found.matched);
    source.retrieved_count = Some(u32::try_from(found.read).unwrap_or(u32::MAX));
    let left_out: Vec<_> = [
        (missing, "trials the registry did not return"),
        (
            found.not_drugs,
            "names registered only as something else, such as a procedure, device, test or radiation",
        ),
        (
            found.shortened,
            "drugs with more other names than the five shown",
        ),
    ]
    .into_iter()
    .filter(|(count, _)| *count > 0)
    .map(|(count, what)| format!("{what}: {count}"))
    .collect();
    if let ReplyData::TrialPage {
        body: Some(body), ..
    } = &mut outcome.body
    {
        body.drugs = Some(TrialDrugs {
            page: String::new(),
            trials_matched: found.matched,
            trials_read: found.read,
            left_out: (!left_out.is_empty()).then(|| left_out.join("; ")),
            items: found.rows.into(),
        });
        body.attribution = ATTRIBUTION.into();
    }
}

/// Cut the page that the caller's token opens, and say in its first words where it stands.
pub(super) fn page(query: &TrialSearch, outcome: &mut Outcome) {
    // The sources, the query and the calls for its targets take room in every page alike.
    let frame = characters(&outcome.sources)
        + characters(&outcome.problems)
        + 2 * characters(&query.first_page())
        + outcome.next.len() * TARGET_CALL
        + characters(&query.intervention());
    let ReplyData::TrialPage {
        body: Some(body), ..
    } = &mut outcome.body
    else {
        return;
    };
    let frame = frame + characters(&body.condition_resolution);
    let Some(drugs) = &mut body.drugs else {
        return;
    };
    let rows = std::mem::take(&mut drugs.items).into_vec();
    let missing = drugs.trials_matched - drugs.trials_read;
    let Some(page) = crate::sized_page::cut(
        rows,
        |row: &TrialDrug| row.drug.name.as_deref(),
        (frame, "no drugs in the matched trials"),
        // Rows still move while trials are missing, so a part always stands at its start.
        (
            query.drug_list_limit(),
            query.next_page().filter(|_| missing == 0),
        ),
        (query.source().source(), &mut outcome.problems),
    ) else {
        // A refusal offers only the search that starts again.
        outcome.next.clear();
        return super::continuation::unavailable(query, outcome);
    };
    drugs.items = page.rows;
    let first = query.first_page();
    let next = if missing > 0 {
        drugs.page = format!(
            "{} of {} trials not read; ask again from the start; {} of {} drugs found so far",
            grouped(missing),
            grouped(drugs.trials_matched),
            page.info.returned,
            page.info.total
        );
        // The pages read so far are stored, so asking again reads on from there.
        Some((StepKind::Restart, first))
    } else {
        drugs.page = page.place;
        (page.next).map(|token| (StepKind::Page, first.at_page(token, 0)))
    };
    outcome.page = Some(page.info);
    if let Some((kind, next)) = next {
        let sources = [query.source().source()];
        let step = Step::run(kind, &sources, Request::SearchTrial(next), false);
        outcome.next.insert(0, step);
    }
}

/// 1629 as 1,629.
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
