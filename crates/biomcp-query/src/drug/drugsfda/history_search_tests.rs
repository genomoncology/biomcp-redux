//! Verify removed-text walk order across DailyMed (newest-to-oldest) and Drugs@FDA (oldest-to-newest)
//! timelines through the shared `HistorySearch` trait without archived zip or PDF downloads.
use super::history_search::{HistorySearch, Path, search};
use biomcp_types::LabelVersionState as State;
use std::collections::BTreeMap;

struct Timeline {
    present_until: usize,
    total: usize,
    limit: usize,
    reverse_when_removed: bool,
    opened: BTreeMap<usize, State>,
    order: Vec<usize>,
}

impl Timeline {
    fn new(present_until: usize, total: usize, limit: usize, reverse_when_removed: bool) -> Self {
        Self {
            present_until,
            total,
            limit,
            reverse_when_removed,
            opened: BTreeMap::new(),
            order: Vec::new(),
        }
    }

    fn last_match(&self) -> Option<usize> {
        self.opened
            .iter()
            .rev()
            .find(|(_, state)| **state == State::Match)
            .map(|(at, _)| *at)
    }
}

impl HistorySearch for Timeline {
    fn len(&self) -> usize {
        self.total
    }

    fn limit(&self) -> usize {
        self.limit
    }

    fn opened_count(&self) -> usize {
        self.opened.len()
    }

    fn open(&mut self, at: usize) -> bool {
        if self.opened.contains_key(&at) {
            return true;
        }
        if at >= self.total || self.opened.len() >= self.limit {
            return false;
        }
        let state = if at < self.present_until {
            State::Match
        } else {
            State::NoMatch
        };
        self.opened.insert(at, state);
        self.order.push(at);
        true
    }

    fn state(&self, at: usize) -> Option<State> {
        self.opened.get(&at).copied()
    }

    fn reverse_when_removed(&self) -> bool {
        self.reverse_when_removed
    }
}

#[test]
fn removed_text_walks_newest_back_for_dailymed_and_oldest_forward_for_drugsfda() {
    let mut dailymed_capped = Timeline::new(6, 21, 10, true);
    assert_eq!(
        search(&mut dailymed_capped),
        Path::Removed,
        "DailyMed timeline with text in first 6 of 21 should classify as Removed"
    );
    assert_eq!(
        dailymed_capped.order,
        vec![0, 20, 19, 18, 17, 16, 15, 14, 13, 12],
        "DailyMed removed search should read both ends then newest back within the limit of 10"
    );

    let mut dailymed_short = Timeline::new(4, 8, 10, true);
    assert_eq!(
        search(&mut dailymed_short),
        Path::Removed,
        "Short DailyMed timeline with removed text should classify as Removed"
    );
    assert_eq!(
        dailymed_short.order,
        vec![0, 7, 6, 5, 4, 3, 2, 1],
        "Short DailyMed removed search should walk every remaining version from newest back"
    );
    assert_eq!(
        dailymed_short.last_match(),
        Some(3),
        "Short DailyMed removed search should find the exact last matching version (index 3)"
    );

    let mut drugsfda_capped = Timeline::new(6, 21, 10, false);
    assert_eq!(
        search(&mut drugsfda_capped),
        Path::Removed,
        "Drugs@FDA timeline with text in first 6 of 21 should classify as Removed"
    );
    assert_eq!(
        drugsfda_capped.order,
        vec![0, 20, 1, 2, 3, 4, 5, 6, 7, 8],
        "Drugs@FDA removed search should read both ends then oldest forward within the limit of 10"
    );
    assert_eq!(
        drugsfda_capped.last_match(),
        Some(5),
        "Drugs@FDA forward walk on 6-of-21 should reach the exact last matching version (index 5)"
    );
}
