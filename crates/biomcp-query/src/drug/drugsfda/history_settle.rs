//! Settle chronology from the complete read state and verify it against the reply, shared by
//! Drugs@FDA and DailyMed label histories.
use biomcp_types::{DrugLabelHistory, LabelVersion, LabelVersionState as State};

/// Chronological read state inspected to settle `first`, `before` and `on_or_before`.
pub(in crate::drug) trait SettleTimeline {
    /// Total number of versions in chronological order.
    fn len(&self) -> usize;
    /// Read state of version `at`, if opened.
    fn state(&self, at: usize) -> Option<State>;
    /// Whether version `at` carries a usable date for ordering/claiming `before`.
    fn has_date(&self, at: usize) -> bool;
    /// Label document link for version `at`, if present.
    fn label_url(&self, at: usize) -> Option<&biodata::Text>;
    /// Whether an upstream gap or truncated history prevents claiming exact first appearance.
    fn has_coverage_gap(&self) -> bool;
    /// Whether earlier versions were excluded by a caller-requested decision window.
    fn omitted_earlier(&self) -> bool;
}

pub(in crate::drug) struct Settled {
    pub(in crate::drug) first: Option<usize>,
    pub(in crate::drug) before: Option<usize>,
    pub(in crate::drug) on_or_before: bool,
    /// True when an unreadable/unopened version inside the requested window, a coverage gap,
    /// or an undated match leaves the reply incomplete; false when `on_or_before` is caused
    /// only by versions outside the user's decision window.
    pub(in crate::drug) incomplete_before: bool,
}

pub(in crate::drug) fn settle<T: SettleTimeline>(search: &T) -> Settled {
    let mut before = None;
    let mut gap = search.has_coverage_gap();
    for at in 0..search.len() {
        match search.state(at) {
            Some(State::Match) => {
                let incomplete = gap || !search.has_date(at);
                return Settled {
                    first: Some(at),
                    before,
                    on_or_before: incomplete || search.omitted_earlier(),
                    incomplete_before: incomplete,
                };
            }
            Some(State::NoMatch) if search.has_date(at) => before = Some(at),
            Some(state) if state.read() => {}
            _ => gap = true,
        }
    }
    Settled {
        first: None,
        before: None,
        on_or_before: false,
        incomplete_before: false,
    }
}

/// Check the fields that will supply the answer, using the finished list of versions read.
/// The list omits unopened versions, so compare its positions with the full timeline.
pub(in crate::drug) fn holds<T: SettleTimeline>(search: &T, reply: &DrugLabelHistory) -> bool {
    let opened: Vec<(usize, State)> = (0..search.len())
        .filter_map(|at| search.state(at).map(|state| (at, state)))
        .collect();
    if reply.read.len() != opened.len()
        || !reply
            .read
            .iter()
            .zip(opened.iter())
            .all(|(listed, (_, state))| listed.state == *state)
    {
        return false;
    }
    let listed = || opened.iter().map(|(at, _)| *at).zip(reply.read.iter());
    let earliest = listed()
        .enumerate()
        .find(|(_, (_, v))| v.state == State::Match);
    let Some((first, (pos, (index, earliest)))) = reply.first.as_ref().zip(earliest) else {
        return reply.first.is_none()
            && earliest.is_none()
            && reply.before.is_none()
            && !reply.on_or_before;
    };
    let same = |stated: &LabelVersion, listed: &LabelVersion, at: usize| {
        stated.state == listed.state
            && stated.submission == listed.submission
            && stated.approved == listed.approved
            && stated.published == listed.published
            && stated.revised == listed.revised
            && stated.label.as_ref() == search.label_url(at)
    };
    first.version.state == State::Match
        && same(&first.version, earliest, index)
        && reply.before.as_ref().is_none_or(|before| {
            before.state == State::NoMatch && listed().take(pos).any(|(at, v)| same(before, v, at))
        })
        && (reply.on_or_before || (index == pos && listed().take(pos).all(|(_, v)| v.state.read())))
}
