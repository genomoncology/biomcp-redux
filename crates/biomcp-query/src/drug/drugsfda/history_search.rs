//! Choose which archived labels to read within the budget, shared by Drugs@FDA and DailyMed.
use super::history_read::is_usable;
use biomcp_types::LabelVersionState as State;
use std::collections::BTreeSet;

/// Bounded chronological label timeline searched by halving, sampling or ordered reads.
pub(in crate::drug) trait HistorySearch {
    /// Total number of versions in chronological order.
    fn len(&self) -> usize;
    /// Maximum number of versions this call may open.
    fn limit(&self) -> usize;
    /// Number of versions opened so far.
    fn opened_count(&self) -> usize;
    /// Open version `at` once; false when the read bound or time limit is spent.
    fn open(&mut self, at: usize) -> bool;
    /// Read state of version `at`, if already opened.
    fn state(&self, at: usize) -> Option<State>;
    /// Whether a removed-text search reads newest-to-oldest (`true`) instead of oldest-to-newest.
    fn reverse_when_removed(&self) -> bool {
        false
    }
}

/// How the search went, for the reply's method.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::drug) enum Path {
    /// Halved; true when a version spread before the first match, read to test the assumption,
    /// also held the text, so the search halved toward it.
    Halved(bool),
    Present,
    /// Both ends lack the text and no version spread between them holds it.
    Absent,
    /// Both ends lack the text and a version spread between them holds it.
    Returned,
    Removed,
    Every(usize),
    Unreadable,
}

/// Read in chronological order from `from`, within the bound.
pub(in crate::drug) fn in_order<S: HistorySearch>(search: &mut S, from: usize) {
    for at in from..search.len() {
        if !search.open(at) {
            break;
        }
    }
}

/// An ordered page continues after its last read. A search resumes at the oldest unopened label.
pub(in crate::drug) fn resume<S: HistorySearch>(search: &S, path: Path) -> Option<usize> {
    match path {
        Path::Every(_) => (0..search.len())
            .rev()
            .find(|&at| search.state(at).is_some())
            .map(|at| at + 1),
        _ => (0..search.len()).find(|&at| search.state(at).is_none()),
    }
}

/// Read the oldest and newest versions, then halve, spread or walk in order as they decide.
pub(in crate::drug) fn search<S: HistorySearch>(search: &mut S) -> Path {
    let count = search.len();
    let Some(low) = earliest(search) else {
        return Path::Unreadable;
    };
    let high = usable(search, (low + 1..count).rev());
    if matches_at(search, low) {
        if let Some(high) = high.filter(|h| !matches_at(search, *h)) {
            if search.reverse_when_removed() {
                in_reverse(search, low + 1, high);
            } else {
                in_order(search, 0);
            }
            return Path::Removed;
        }
        return Path::Present;
    }
    match high {
        Some(high) if matches_at(search, high) => {
            // Spend remaining reads checking for earlier appearances.
            let before = halve(search, low, high);
            let earlier = spread(search, low, before);
            if let Some(earlier) = earlier {
                halve(search, low, earlier);
            }
            Path::Halved(earlier.is_some())
        }
        _ => {
            if let Some(held) = spread(search, low, high.unwrap_or(low)) {
                halve(search, low, held);
                Path::Returned
            } else {
                Path::Absent
            }
        }
    }
}

/// The first usable version in `order`, opening as it goes.
fn usable<S: HistorySearch>(search: &mut S, order: impl Iterator<Item = usize>) -> Option<usize> {
    for at in order {
        if !search.open(at) {
            return None;
        }
        if search.state(at).is_some_and(is_usable) {
            return Some(at);
        }
    }
    None
}

fn matches_at<S: HistorySearch>(search: &S, at: usize) -> bool {
    search.state(at) == Some(State::Match)
}

/// Halve between a version without the text and a later one with it.
fn halve<S: HistorySearch>(search: &mut S, mut low: usize, mut high: usize) -> usize {
    // Versions already read between them narrow the range before any new read.
    if let Some(at) = (low + 1..high).find(|&at| matches_at(search, at)) {
        high = at;
    }
    if let Some(at) = (low + 1..high)
        .rev()
        .find(|&at| search.state(at).is_some_and(is_usable))
    {
        low = at;
    }
    let mut toward_match = false;
    while high - low > 1 {
        let middle = (low + high) / 2;
        // An unread midpoint gives no direction. Try halfway toward the known match
        // before using more reads near that midpoint.
        let nearer_match = middle + (high - middle) / 2;
        let next = toward_match
            .then_some(nearer_match)
            .into_iter()
            .chain(
                (1..high - low).flat_map(|step| [middle + step / 2, middle.wrapping_sub(step / 2)]),
            )
            .filter(|at| low < *at && *at < high)
            .find(|at| search.state(*at).is_none());
        let Some(at) = next else { break };
        if !search.open(at) {
            break;
        }
        toward_match = false;
        match search.state(at) {
            Some(State::Match) => high = at,
            Some(state) if is_usable(state) => low = at,
            _ => toward_match = at == middle,
        }
    }
    low
}

/// Read newest-to-oldest within `[start, end)`, stopping when the bound is spent.
fn in_reverse<S: HistorySearch>(search: &mut S, start: usize, end: usize) {
    for at in (start..end).rev() {
        if !search.open(at) {
            break;
        }
    }
}

/// Read versions spread evenly between `low` and `high` with the reads left; the earliest
/// that holds the text.
fn spread<S: HistorySearch>(search: &mut S, low: usize, high: usize) -> Option<usize> {
    if high <= low + 1 {
        return None;
    }
    let left = search.limit().saturating_sub(search.opened_count());
    let picks: BTreeSet<usize> = (1..=left)
        .map(|step| low + step * (high - low) / (left + 1))
        .filter(|at| low < *at && *at < high && search.state(*at).is_none())
        .collect();
    for at in picks {
        if !search.open(at) {
            break;
        }
    }
    (low + 1..high).find(|&at| matches_at(search, at))
}

/// The earliest usable version: the oldest, or, when it cannot be read, the earliest found by
/// halving toward the newest usable one, so older unreadable labels do not spend the reads.
fn earliest<S: HistorySearch>(search: &mut S) -> Option<usize> {
    let count = search.len();
    // Try the first two versions in order before probing for a readable label.
    if let Some(early) = usable(search, 0..count.min(2)) {
        return Some(early);
    }
    let (mut low, mut high) = (1, usable(search, (2..count).rev())?);
    while high - low > 1 {
        let middle = (low + high) / 2;
        if !search.open(middle) {
            break;
        }
        if search.state(middle).is_some_and(is_usable) {
            high = middle;
        } else {
            low = middle;
        }
    }
    Some(high)
}
