//! A list of drugs answers in place of trial rows, cut into pages that every app passes on whole.
use crate::{Outcome, next::Step};
use biodata::Text;
use biomcp_adapters::ctgov::Drugs;
use biomcp_types::{
    PageInfo, ReplyData, Request, SourceOutcome, StepKind, TrialDrug, TrialDrugs, TrialSearch,
};
use sha2::{Digest, Sha256};

const ATTRIBUTION: &str = "ClinicalTrials.gov; drug names as registered; a row does not say that \
    the drug acts on the target";
/// Most characters of a reply. Some apps cut a longer one in the middle: replies of 27,000 to
/// 32,000 characters arrived as 20,600 (measured 2026-12-28).
const REPLY: usize = 18_000;
/// Characters kept for what the page itself adds: its place, the next call and field names.
const FRAME: usize = 1_200;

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
    // The sources and the query take room in every page alike.
    let frame = FRAME
        + characters(&outcome.sources)
        + characters(&outcome.problems)
        + 2 * characters(&query.first_page());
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
    let sizes: Vec<_> = rows.iter().map(|row| characters(row) + 1).collect();
    let (room, total) = (REPLY.saturating_sub(frame), rows.len());
    let mark = mark(&rows);
    let missing = drugs.trials_matched - drugs.trials_read;
    let from = match query.next_page() {
        // Rows still move while trials are missing, so a part always stands at its start.
        Some(token) if missing == 0 => {
            let Some(from) = (0..total).find(|from| token.as_str() == opens(*from, &mark)) else {
                return super::continuation::unavailable(query, outcome);
            };
            from
        }
        _ => 0,
    };
    let to = from + fitting(&sizes, from, room);
    drugs.items = rows.into_iter().skip(from).take(to - from).collect();
    outcome.page = Some(PageInfo {
        offset: count(from),
        returned: count(to - from),
        total: total as u64,
        pool: None,
        truncated: None,
    });
    let first = query.first_page();
    let next = if missing > 0 {
        drugs.page = format!(
            "{} of {} trials not read; ask again from the start; {to} of {total} drugs found so far",
            grouped(missing),
            grouped(drugs.trials_matched)
        );
        // The pages read so far are stored, so asking again reads on from there.
        Some((StepKind::Restart, first))
    } else {
        let token = (to < total)
            .then(|| Text::new(&opens(to, &mark)))
            .and_then(|token| {
                crate::next::checked(token, query.source().source(), &mut outcome.problems)
            });
        // A cached source states itself in a few characters more, so an earlier reply can have
        // cut its pages a row away from these.
        let number = starts(&sizes, 0, room)
            .enumerate()
            .min_by_key(|(_, start)| start.abs_diff(from))
            .map_or(1, |(before, _)| before + 1);
        let pages = number + starts(&sizes, to, room).count();
        drugs.page = place((number, pages), (from, to, total), token.as_ref());
        token.map(|token| (StepKind::Page, first.at_page(token, 0)))
    };
    if let Some((kind, next)) = next {
        let sources = [query.source().source()];
        let step = Step::run(kind, &sources, Request::SearchTrial(next), false);
        outcome.next.insert(0, step);
    }
}

/// A mark of the whole list in its order. A later page carries it, so a list that changed since
/// is refused, never cut at a row that has moved.
fn mark(rows: &[TrialDrug]) -> String {
    let mut hash = Sha256::new();
    for name in rows.iter().filter_map(|row| row.drug.name.as_deref()) {
        hash.update(name);
        hash.update([0]);
    }
    let mark = hash.finalize();
    mark.iter()
        .take(4)
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// The token that opens the page from this row of this list on.
fn opens(from: usize, mark: &str) -> String {
    format!("{from}-{mark}")
}

/// Where the pages from here on start.
fn starts(sizes: &[usize], from: usize, room: usize) -> impl Iterator<Item = usize> {
    std::iter::successors(Some(from), move |at| Some(at + fitting(sizes, *at, room)))
        .take_while(|at| *at < sizes.len())
}

/// How many rows from here fit; a page always holds one.
fn fitting(sizes: &[usize], from: usize, room: usize) -> usize {
    let mut used = 0;
    let fit = sizes
        .iter()
        .skip(from)
        .take_while(|size| {
            used += **size;
            used <= room
        })
        .count();
    fit.max(usize::from(from < sizes.len()))
}

fn place(
    (number, pages): (usize, usize),
    (from, to, total): (usize, usize, usize),
    token: Option<&Text>,
) -> String {
    if total == 0 {
        return "no drugs in the matched trials".into();
    }
    let shown = if from == 0 {
        format!("{to} of {total} drugs")
    } else {
        format!("drugs {} to {to} of {total}", from + 1)
    };
    let next = token.map_or_else(
        || "last page".into(),
        |token| format!("next call: the same with next_page {token}"),
    );
    format!("page {number} of {pages}, {shown}; {next}")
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

fn characters(value: &impl serde::Serialize) -> usize {
    serde_json::to_string(value).map_or(0, |text| text.chars().count())
}

fn count(rows: usize) -> u32 {
    u32::try_from(rows).unwrap_or(u32::MAX)
}
