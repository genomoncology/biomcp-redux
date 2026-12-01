//! ESearch distinguishes an unindexed phrase from an unsupported search field.
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct SearchErrors {
    fieldsnotfound: Vec<String>,
    phrasesnotfound: Vec<String>,
}

impl SearchErrors {
    pub(super) fn allows_result(&self, total: u64, returned: usize) -> bool {
        self.fieldsnotfound.is_empty()
            && (self.phrasesnotfound.is_empty() || (total == 0 && returned == 0))
    }
}
