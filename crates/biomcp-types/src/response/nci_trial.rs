//! NCI trial cards hold BioData trial records; BioMCP adds the site match, previews and paging.
use crate::{NctId, TrialGet, TrialSearch};
use serde::{Deserialize, Serialize};
/// NCI trial card without registry status or phase coercion.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct NciTrial {
    /// Registry identity and native protocol values.
    #[serde(flatten)]
    pub protocol: biodata::TrialProtocol,
    /// First site with an exact case-insensitive organization name, in source order.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub matched_site: Option<biodata::TrialSiteSummary>,
    /// Number of sites with that name, without deduplication; present only for facility searches.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub matching_sites: Option<u32>,
    /// Entries with the exact searched biomarker code, preserving source order and native fields.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub matched_biomarkers: Box<[biodata::TrialBiomarker]>,
    /// Native short summary, only on exact retrieval.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<crate::NciTextPage>,
    /// Publisher-provided disease concepts in source order.
    pub diseases: crate::TrialRecords<biodata::TrialDiseaseRef>,
}
/// NCI search page in native order with native count.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct NciTrialPage {
    /// Source rows, never merged with another provider.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(with = "Box<[NciTrial]>", extend("default" = [])))]
    pub items: Option<Box<[NciTrial]>>,
    /// Exact source parameters, excluding credentials.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub request: Box<[crate::TrialParameter]>,
    /// Exact condition identity and source-provided mapping, absent for literal text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub condition_resolution: Option<crate::TrialConditionResolution>,
    /// Publisher attribution.
    pub attribution: Box<str>,
}
impl super::ResponseBody for NciTrialPage {
    const SCHEMA: &'static str = "biomcp.nci-trial-page/15";
    type Query = TrialSearch;
}
/// Independent exact NCI answers in caller order.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct NciTrialCards {
    /// One independent answer per requested identity.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub items: Box<[NciTrialItem]>,
    /// Publisher attribution.
    pub attribution: Box<str>,
}
impl super::ResponseBody for NciTrialCards {
    const SCHEMA: &'static str = "biomcp.nci-trial-cards/13";
    type Query = TrialGet;
}
/// An exact NCI card and its source state.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct NciTrialItem {
    /// Exact caller identity.
    pub input: NctId,
    /// Independent retrieval state.
    pub status: crate::Status,
    /// Native source card, absent after failure or confirmed absence.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card: Option<NciTrial>,
    /// Original reply retrieval time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fetched: Option<u64>,
    /// Explicitly requested, source-native sections.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sections: Option<crate::NciTrialSections>,
    /// Proven sections omitted from this request.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub more: Box<[crate::TrialSection]>,
    /// Requested sections without proven public-tier support.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub unsupported_sections: Box<[crate::TrialSection]>,
}
