//! Gather drug names for searches that widen multiple typed names.
use super::name_fit::openfda;
use super::search_names::{bounded, label_names, resolve, salt_base};
use crate::{Ctx, Outcome, status};
use biodata::Text;
use biomcp_fetch::Deadline;
use biomcp_types::{ReplyData, Source, SourceNotice, SourceOutcome, Status};

/// What the lookups for a search's typed names found, kept for its later pages.
pub(crate) struct Gathered {
    pub names: Vec<Text>,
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
    mut names: Vec<Text>,
    fits: impl Fn(&[Text]) -> bool,
) -> Gathered {
    let mut out = status::empty(ReplyData::PoolError { mismatch: false });
    let mut omitted = 0;
    let mut unsettled = Vec::new();
    let mut left_out = Vec::new();
    let mut failed = false;
    bounded(deadline, |lookup| {
        for input in inputs {
            let found = resolve(cx, input, &mut out, lookup, openfda);
            failed |= found.failed;
            unsettled.extend(found.unsettled.map(str::to_owned));
            left_out.extend(found.left_out);
            let mut stated = found.names;
            // A brand states its salt form and a generic its molecule, so each also takes the
            // other form's names; Gleevec and imatinib search the same set (1405).
            let (forms, plain) = related_forms(cx, input, &stated, &mut out, lookup);
            stated.extend(plain);
            for related in forms {
                let more = resolve(cx, &related, &mut out, lookup, openfda);
                left_out.extend(more.left_out);
                stated.push(related);
                stated.extend(more.names);
            }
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

/// Most other forms one typed name adds: its molecule and one salt form.
const RELATED_FORMS: usize = 2;

/// The other forms of a drug to look up beside the typed name: the molecule of a salt the names
/// state, and, when no name states a salt, the salt form its FDA label names; then the label's
/// other names, which are searched as stated.
fn related_forms<'a>(
    cx: &Ctx<'a>,
    input: &Text,
    stated: &[Text],
    out: &mut Outcome,
    lookup: &mut Deadline<'a>,
) -> (Vec<Text>, Vec<Text>) {
    let known = |name: &str, list: &[Text]| {
        biomcp_types::same_spelling(name, input.as_str())
            || list
                .iter()
                .any(|n| biomcp_types::same_spelling(n.as_str(), name))
    };
    let all = || std::iter::once(input).chain(stated);
    let mut salts: Vec<Text> = all()
        .filter(|n| salt_base(n.as_str()).is_some())
        .cloned()
        .collect();
    let mut labelled = Vec::new();
    if salts.is_empty() {
        labelled = label_names(cx, input, out, lookup);
        salts = labelled
            .iter()
            .filter(|n| salt_base(n.as_str()).is_some())
            .cloned()
            .collect();
    }
    let mut forms: Vec<Text> = Vec::new();
    for salt in &salts {
        let base = salt_base(salt.as_str()).and_then(|base| Text::new(base).ok());
        for form in base.into_iter().chain([salt.clone()]) {
            if forms.len() < RELATED_FORMS && !known(form.as_str(), &forms) {
                forms.push(form);
            }
        }
    }
    // The label's own names, such as its brand, are searched as stated.
    let plain = labelled
        .into_iter()
        .filter(|n| !known(n.as_str(), stated) && !known(n.as_str(), &forms))
        .collect();
    (forms, plain)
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
