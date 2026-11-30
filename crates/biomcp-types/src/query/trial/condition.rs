use super::{Text, TrialSearch, TrialSource};

impl TrialSearch {
    /// Whether the source must search the registered condition phrase without expansion.
    pub fn exact_condition(&self) -> bool {
        self.0.exact_condition
    }

    /// Search a registered condition spelling with the other filters retained.
    pub fn exact_condition_search(&self, registered: Text) -> Option<Self> {
        if self.source() != TrialSource::Ctgov
            || self.condition().is_empty()
            || self.exact_condition()
        {
            return None;
        }
        let mut next = self.first_page();
        next.0.condition = Box::new([registered]);
        next.0.exact_condition = true;
        Some(next)
    }
}
