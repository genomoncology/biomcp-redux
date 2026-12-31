use serde::{Deserialize, Serialize};
/// Registry page preserving source order and source processing time.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct TrialPage {
    /// With --drugs, in place of rows: the drugs of the matched trials, one page of them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drugs: Option<TrialDrugs>,
    /// With --drug-stages, in place of rows: how far each asked drug is in trials.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drug_stages: Option<super::TrialDrugStages>,
    /// Native study headers in registry order.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(with = "Box<[crate::TrialHeader]>", extend("default" = [])))]
    pub items: Option<Box<[crate::TrialHeader]>>,
    /// Registry's source processing timestamp, independently of retrieval time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_updated: Option<crate::SourceUpdated>,
    /// Unresolved gene identity, without a registry request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gene_resolution: Option<crate::GeneResolution>,
    /// Exact condition identity and source-provided mapping, absent for literal text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub condition_resolution: Option<crate::TrialConditionResolution>,
    /// With --site-count, in place of rows: facilities in the most matched trials.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub site_counts: Option<TrialSiteCounts>,
    /// Publisher attribution.
    pub attribution: String,
}

/// Facilities counted across the matched trials read, each name exactly as the registry
/// writes it with its city and country; different spellings of one facility stay apart.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct TrialSiteCounts {
    /// Registry total of matched trials.
    pub trials_matched: u64,
    /// Number of trial records read across the returned registry pages.
    pub trials_read: u64,
    /// Distinct facility, city and country rows among the trials read.
    pub facilities_total: u64,
    /// Facilities by number of trials, most first, then by name.
    pub facilities: Box<[TrialSiteCount]>,
}

/// One registered facility and the number of trials read that list it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(transform = site_count_fields))]
pub struct TrialSiteCount {
    /// The registry's facility name, city and country for the site; a counted site always
    /// names its facility.
    #[serde(flatten)]
    pub site: biodata::TrialLocation,
    /// Trials read that list this site.
    pub trials: u64,
}

/// A counted site fills only the facility, city and country, and always the facility.
#[cfg(feature = "schema")]
fn site_count_fields(schema: &mut schemars::Schema) {
    offer(
        schema,
        &["facility", "city", "country", "trials"],
        "facility",
        "Facility name as registered; a counted site always names one.",
    );
}

/// A listed drug fills only the registry's name and other names, and always the name.
#[cfg(feature = "schema")]
fn drug_fields(schema: &mut schemars::Schema) {
    offer(
        schema,
        &["name", "other_names", "words", "trials", "url"],
        "name",
        "Name as the linked trial registers it.",
    );
}

/// Offer only the fields a row fills of the registry's record, with the one that names it
/// required.
#[cfg(feature = "schema")]
fn offer(schema: &mut schemars::Schema, filled: &[&str], named: &str, description: &str) {
    if let Some(properties) = schema
        .get_mut("properties")
        .and_then(|properties| properties.as_object_mut())
    {
        properties.retain(|name, _| filled.contains(&name.as_str()));
        properties.insert(
            named.into(),
            schemars::json_schema!({ "description": description, "type": "string" }).to_value(),
        );
    }
    if let Some(required) = schema
        .get_mut("required")
        .and_then(|required| required.as_array_mut())
    {
        required.retain(|name| name.as_str().is_some_and(|name| filled.contains(&name)));
        if !required.iter().any(|name| name == named) {
            required.insert(0, named.into());
        }
    }
}
impl super::ResponseBody for TrialPage {
    const SCHEMA: &'static str = "biomcp.trial-page/21";
    type Query = crate::TrialSearch;
}

/// The drugs named by the matched trials read, each name once. Partners of a target's drug are
/// among them; BioMCP doesn't decide what acts on the target.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct TrialDrugs {
    /// Which page of the drugs this is and, when there is more, the next call.
    pub page: String,
    /// Registry total of matched trials.
    pub trials_matched: u64,
    /// Number of trial records read across the returned registry pages.
    pub trials_read: u64,
    /// What the list leaves out; absent when nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub left_out: Option<String>,
    /// Drugs that a trial's own words tie to the target first, then drugs whose own name does,
    /// then by number of trials.
    #[cfg_attr(feature = "schema", schemars(extend("default" = [])))]
    pub items: Box<[TrialDrug]>,
}

/// One drug name as registered. Spellings that differ only in case, hyphen or space are one row.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(transform = drug_fields))]
pub struct TrialDrug {
    /// The linked trial's name for the drug and at most five of its other names.
    #[serde(flatten)]
    pub drug: biodata::TrialIntervention,
    /// The linked trial's own words that tie the drug to the target; absent when it has none or
    /// they are in doubt, which doesn't say that the drug has another target.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub words: Option<Box<str>>,
    /// Trials read that name the drug.
    pub trials: u64,
    /// One of those trials; its link ends in the trial's ID.
    pub url: Box<str>,
}

/// One exact source request parameter, in canonical name order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct TrialParameter {
    /// Native parameter name.
    pub name: String,
    /// Exact unencoded parameter value.
    pub value: String,
}
