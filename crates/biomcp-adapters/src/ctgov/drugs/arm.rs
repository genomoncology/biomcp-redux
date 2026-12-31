//! The arms of a trial: whether a drug is under test or only a comparator.
use super::key;
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ArmGroup {
    #[serde(rename = "type")]
    kind: Option<Box<str>>,
    /// Each with its type before it: "Biological: Gardasil".
    intervention_names: Option<Vec<Box<str>>>,
}

/// Whether a trial gives a drug outside its comparator arms. A drug in no arm counts.
pub(super) fn studied(arms: &[ArmGroup], drug: &str) -> bool {
    let mut giving = arms.iter().filter(|arm| arm.gives(drug)).peekable();
    giving.peek().is_none() || giving.any(|arm| !arm.compares())
}

/// Whether an arm type is a comparator or blank control (`*_COMPARATOR` or `NO_INTERVENTION`).
pub(crate) fn is_comparator_kind(kind: Option<&str>) -> bool {
    kind.is_some_and(|kind| kind.ends_with("COMPARATOR") || kind == "NO_INTERVENTION")
}

/// Strip ClinicalTrials.gov's leading intervention-type prefix (`"Drug: Sotorasib"` -> `"Sotorasib"`).
pub(crate) fn strip_type_prefix(name: &str) -> &str {
    name.split_once(": ")
        .map_or(name, |(_, bare)| bare)
}

impl ArmGroup {
    fn compares(&self) -> bool {
        is_comparator_kind(self.kind.as_deref())
    }

    fn gives(&self, drug: &str) -> bool {
        self.intervention_names.iter().flatten().any(|name| {
            name.split_once(": ")
                .is_some_and(|(_, name)| key(name) == drug)
        })
    }
}
