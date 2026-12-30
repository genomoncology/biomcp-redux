//! Drugs in the NCI Thesaurus: by name, or by the target that NCI ties them to.
use biodata::NcitId;
use serde::{Deserialize, Serialize};

/// The drugs of one Thesaurus search.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DrugNcitPage {
    /// The list, cut into pages.
    pub drugs: NcitDrugs,
    /// Whose data this is and how to read it.
    pub attribution: String,
}
impl crate::ResponseBody for DrugNcitPage {
    const SCHEMA: &'static str = "biomcp.drug-ncit-page/1";
    type Query = super::DrugSearch;
}

/// Drugs that NCI ties to the target, or that carry the typed name, each once.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct NcitDrugs {
    /// Which page of the drugs this is and, when there is more, the next call.
    pub page: String,
    /// Thesaurus version that the records name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<Box<str>>,
    /// The Thesaurus's own concepts for the target that drugs are tied to.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub targets: Box<[NcitTarget]>,
    /// What the list leaves out; absent when nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub left_out: Option<String>,
    /// First the drugs whose target field names the target, then those that only stand in a class
    /// of drugs against it; each part by name.
    #[cfg_attr(feature = "schema", schemars(extend("default" = [])))]
    pub items: Box<[NcitDrug]>,
}

/// One target concept, such as a protein or one of its mutations.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct NcitTarget {
    /// NCI Thesaurus code.
    pub id: NcitId,
    /// NCI's name, without the reference sequence of a mutation.
    pub name: Box<str>,
    /// Drugs whose target field names this concept.
    pub drugs: u64,
}

/// One drug concept.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct NcitDrug {
    /// NCI's preferred name.
    pub name: Box<str>,
    /// At most five of NCI's code names and brands.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub other_names: Box<[Box<str>]>,
    /// Everything in NCI's target field for the drug, with the mutation if NCI names one.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub target: Box<[Box<str>]>,
    /// Classes against the target that the drug stands in, given only when its target field
    /// doesn't name that target: a class can hold a drug that acts on something else.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub class: Box<[Box<str>]>,
    /// NCI Thesaurus code.
    pub id: NcitId,
    /// The concept's page.
    pub url: Box<str>,
}
