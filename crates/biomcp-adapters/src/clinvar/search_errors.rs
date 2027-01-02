//! ESearch distinguishes an unindexed phrase from an unsupported search field.
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize)]
pub(super) struct SearchErrors {
    fieldsnotfound: Vec<String>,
    phrasesnotfound: Vec<String>,
    #[serde(flatten)]
    other: BTreeMap<String, serde::de::IgnoredAny>,
}

impl SearchErrors {
    /// The phrases ESearch says are in no index, such as `clinsig p[prop]`.
    pub(super) fn unknown(self) -> Vec<Box<str>> {
        self.phrasesnotfound.into_iter().map(Into::into).collect()
    }

    pub(super) fn allows_result(&self, total: u64, returned: usize) -> bool {
        self.other.is_empty()
            && self.fieldsnotfound.is_empty()
            && (self.phrasesnotfound.is_empty() || (total == 0 && returned == 0))
    }
}
