//! Gather drug names for searches that widen multiple typed names.
use super::name_fit::openfda;
use super::search_names::{Resolved, UNFINISHED, bounded, record_evidence, resolve, stated};
use crate::{Ctx, Outcome, status};
use biodata::Text;
use biomcp_fetch::Deadline;
use biomcp_types::{
    DrugSource, ReplyData, SearchName, Source, SourceNotice, SourceOutcome, SourceState,
    SourceStatus, Status,
};

/// What the lookups for a search's typed names found, kept for its later pages.
pub(crate) struct Gathered {
    pub names: Vec<SearchName>,
    pub sources: Vec<SourceOutcome>,
    pub problems: Vec<biomcp_types::Problem>,
    /// Why a typed name stayed as typed, for the one notice on the searched source.
    pub unsettled: Vec<String>,
    /// Each stated name left out with its short reason, for the same notice.
    pub left_out: Vec<String>,
    /// A lookup failed and no later source gave names, so the search may miss records.
    pub failed: bool,
}

/// Look up each typed name under the lookup share and add every stated name the searching
/// provider can still take, starting from `names`. The searched source carries the one notice
/// that says what was searched, so the lookups' own notices are dropped.
pub(crate) fn gather<'a, 'q>(
    cx: &Ctx<'a>,
    deadline: &mut Deadline<'a>,
    inputs: impl IntoIterator<Item = &'q Text>,
    mut names: Vec<SearchName>,
    fits: impl Fn(&[SearchName]) -> bool,
) -> Gathered {
    let mut out = status::empty(ReplyData::PoolError { mismatch: false });
    let mut omitted = 0;
    let mut unsettled = Vec::new();
    let mut left_out = Vec::new();
    let mut failed = false;
    bounded(cx, deadline, |lookup| {
        for input in inputs {
            let found = resolve(cx, input, &mut out, lookup, openfda);
            failed |= found.failed;
            let mut note = found.unsettled;
            left_out.extend(found.left_out);
            let mut stated = found.names;
            // A brand states its salt form and a generic its molecule, so each also takes the
            // other form's names; Gleevec and imatinib search the same set (1405).
            if let Some(molecule) = molecule_form(input, &stated) {
                let more = molecule_names(cx, &molecule, &mut out, lookup);
                if more.failed {
                    failed = true;
                    note = note.or(more.unsettled);
                }
                left_out.extend(more.left_out);
                stated.extend(super::search_names::stated(vec![molecule]));
                stated.extend(more.names);
            }
            unsettled.extend(note.map(str::to_owned));
            for name in stated {
                if names
                    .iter()
                    .any(|prior| prior.as_str().eq_ignore_ascii_case(name.as_str()))
                {
                    continue;
                }
                let mut candidate = names.clone();
                candidate.push(name);
                if fits(&candidate) {
                    names = candidate;
                } else {
                    omitted += 1;
                }
            }
        }
    });
    drop_notices(&mut out.sources);
    if omitted != 0 {
        left_out.push(format!("{omitted} past query size"));
    }
    Gathered {
        names,
        sources: out.sources,
        problems: out.problems,
        unsettled,
        left_out,
        failed,
    }
}

/// The salt form's molecule's own names. When the lookup's share is already spent, no read is
/// started: the molecule name is still searched, and the search says partial because the name
/// lookup ran out of time, rather than listing every name source a second time as skipped
/// beside the rows that answered (1436). A molecule lookup that does not finish says so the same
/// way, since the names searched came from the typed name's own source.
fn molecule_names<'a>(
    cx: &Ctx<'a>,
    molecule: &Text,
    out: &mut Outcome,
    lookup: &mut Deadline<'a>,
) -> Resolved {
    if lookup.remaining().is_zero() {
        return Resolved {
            failed: true,
            unsettled: Some(super::search_names::GUESSED),
            ..Resolved::default()
        };
    }
    let mut more = resolve(cx, molecule, out, lookup, openfda);
    if more.failed {
        more.unsettled = Some(if lookup.remaining().is_zero() {
            super::search_names::GUESSED
        } else {
            super::resolver::UNREAD
        });
    }
    more
}

/// The one salt and ester word list (1420), which Drugs@FDA and label generic-name matching
/// also read.
const SALT_WORDS: &[&str] = &biomcp_types::DrugNameMatch::SALT_OR_ESTER_WORDS;

/// Ions a mineral salt is named for, as potassium in potassium chloride. Left alone after its
/// salt word is stripped, such a word names every salt of that ion, not one molecule.
const MINERAL_WORDS: &[&str] = &[
    "aluminum", "ammonium", "barium", "copper", "cupric", "ferric", "ferrous", "iron", "lithium",
    "silver", "zinc",
];

/// A salt form's molecule name, as imatinib for IMATINIB MESYLATE; `None` for a name with no
/// salt word after its molecule, or a mineral salt such as potassium chloride, whose base
/// potassium would also search potassium nitrate and every other potassium product.
pub(crate) fn salt_base(name: &str) -> Option<&str> {
    let mut base = name.trim();
    let mut stripped = false;
    while let Some((head, last)) = base.rsplit_once(' ') {
        if !SALT_WORDS
            .iter()
            .any(|salt| salt.eq_ignore_ascii_case(last))
        {
            break;
        }
        base = head.trim_end();
        stripped = true;
    }
    let mineral = SALT_WORDS
        .iter()
        .chain(MINERAL_WORDS)
        .any(|word| word.eq_ignore_ascii_case(base));
    (stripped && !base.is_empty() && !mineral).then_some(base)
}

/// The molecule of a salt form the typed name states, such as imatinib for Gleevec's IMATINIB
/// MESYLATE, when it is not the typed name itself. Searching the molecule name also finds labels
/// and recalls that name only its salt, so a generic needs no salt lookup of its own.
fn molecule_form(input: &Text, stated: &[SearchName]) -> Option<Text> {
    std::iter::once(input)
        .chain(stated.iter().map(SearchName::text))
        .filter_map(|name| salt_base(name.as_str()))
        .find(|base| {
            !biomcp_types::same_spelling(base, input.as_str())
                && !stated
                    .iter()
                    .any(|name| biomcp_types::same_spelling(name.as_str(), base))
        })
        .and_then(|base| Text::new(base).ok())
}

/// Drop the lookups' name notices from their sources, so the searched source can carry the one
/// notice that says what was searched.
fn drop_notices(sources: &mut [SourceOutcome]) {
    for source in sources {
        source
            .notices
            .retain(|notice| !matches!(notice, SourceNotice::DrugNameSearch { .. }));
    }
}

/// Mark a search partial when its name lookup did not finish, with the `incomplete` entry at
/// the name notice `notice` on source row `index`. A failed search stays failed.
pub(crate) fn unfinished(out: &mut Outcome, source: Source, index: usize, notice: usize) {
    if out.status() == Status::Failed {
        return;
    }
    status::item(out, true, false, true);
    let at = format!("/sources/{index}/notices/{notice}")
        .parse()
        .unwrap_or_else(|_| biodata::text!("/sources"));
    status::missing(out, at, source, None);
}

/// When `failed`, mark a search partial at the first lookup row that left its name search
/// unfinished, a skipped or failed row carrying the name notice, or else as a whole (1420).
pub(crate) fn unfinished_lookup(out: &mut Outcome, failed: bool) {
    if !failed {
        return;
    }
    let found = out.sources.iter().enumerate().find_map(|(index, row)| {
        let notice = row
            .notices
            .iter()
            .position(|notice| matches!(notice, SourceNotice::DrugNameSearch { .. }))?;
        matches!(row.state, SourceState::Skipped | SourceState::Failed)
            .then_some((row.source, index, notice))
    });
    match found {
        Some((source, index, notice)) => unfinished(out, source, index, notice),
        None if out.status() != Status::Failed => status::item(out, true, false, true),
        None => {}
    }
}

/// Why the term stayed as typed: the caller disabled MyChem, the drug-name source (1416).
const SOURCE_OFF: &str = "name source disabled";

/// Say why the term stayed as typed, when a source failed or stated several structures, and
/// why the record read did not settle, when it did not.
pub(super) fn unexpanded(
    out: &mut Outcome,
    input: &Text,
    (mut failed, ambiguous): (Vec<SourceOutcome>, Option<Vec<SourceOutcome>>),
    guessed: Option<&'static str>,
) -> Resolved {
    let typed = vec![input.clone()];
    if !failed.is_empty() || (guessed.is_some() && ambiguous.is_none()) {
        // The phrase read settled nothing either, or a later source ran out of time after the
        // record read did; MyChem's row carries the record read's reason, first (1436).
        let timed_out = guessed == Some(super::search_names::GUESSED);
        let mychem = DrugSource::Mychem.source();
        if failed.is_empty() || (timed_out && !failed.iter().any(|row| row.source == mychem)) {
            let row = SourceStatus::Failed(guessed.map(super::resolver::guess_reason));
            failed.insert(0, biomcp_adapters::registry::outcome(mychem, row));
        }
        skip_failed(&mut failed);
        let off = guessed == Some(super::resolver::DISABLED) && ambiguous.is_none();
        let message = if off {
            "MyChem, the drug-name source, is disabled, so names were not expanded; searched \
             only the typed term. Records under the drug's other names may be missing."
                .to_owned()
        } else {
            let mut message = "Drug-name lookups did not finish, so names were not expanded; \
                       searched only the typed term. Records under the drug's other names \
                       may be missing; repeat the search to retry the lookup."
                .to_owned();
            message.push_str(&super::resolver::guess_note(guessed));
            message
        };
        record_evidence(out, failed, input, &typed, message);
        return Resolved {
            names: Vec::new(),
            failed: true,
            unsettled: Some(if off { SOURCE_OFF } else { UNFINISHED }),
            left_out: Vec::new(),
        };
    }
    if let Some(evidence) = ambiguous {
        let mut message = "The name matches more than one drug structure; \
                       searched the typed term without expansion."
            .to_owned();
        message.push_str(&super::resolver::guess_note(guessed));
        record_evidence(out, evidence, input, &typed, message);
        return Resolved {
            names: stated(typed),
            failed: false,
            unsettled: Some("name fits several drugs"),
            left_out: Vec::new(),
        };
    }
    Resolved::default()
}

fn skip_failed(evidence: &mut [SourceOutcome]) {
    for source in evidence {
        if source.state == SourceState::Failed {
            source.set_status(SourceStatus::Skipped(source.reason));
        }
    }
}
