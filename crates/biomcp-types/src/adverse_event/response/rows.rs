use biodata::{FaersPatient, FaersReporter, ReportDate};
use serde::{Deserialize, Serialize};
/// Native patient facts with the published word beside the sex code.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct AdverseEventPatient {
    /// Unchanged native patient values.
    #[serde(flatten)]
    pub native: FaersPatient,
    /// Published word for the sex code, when the code is on openFDA's list.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sex_label: Option<Box<str>>,
    /// Published word for the age unit code (800-805), when the code is on openFDA's list.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub age_unit_label: Option<Box<str>>,
}
/// One present coded value that is not on openFDA's published list for its field.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct AdverseEventUnmappedCode {
    /// openFDA field name, such as `patient.patientsex`.
    pub field: Box<str>,
    /// Unchanged source code.
    pub code: Box<str>,
}
/// Native reporter facts with the published word beside the qualification code.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct AdverseEventReporter {
    /// Unchanged native reporter values.
    #[serde(flatten)]
    pub native: FaersReporter,
    /// Published word for the qualification code, when the code is on openFDA's list.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub qualification_label: Option<Box<str>>,
}
/// Lengths of present native harmonized lists; missing stays absent.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct AdverseEventIdentityCounts {
    /// Actual native unii list length.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unii: Option<u32>,
    /// Actual native rxcui list length.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rxcui: Option<u32>,
    /// Actual native product_ndc list length.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub product_ndc: Option<u32>,
    /// Actual native package_ndc list length.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub package_ndc: Option<u32>,
    /// Actual native spl_id list length.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spl_id: Option<u32>,
    /// Actual native spl_set_id list length.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spl_set_id: Option<u32>,
    /// Actual native application_number list length.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub application_number: Option<u32>,
}
/// One absolute native drug row without its unbounded identifier arrays.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct AdverseEventDrug {
    /// Absolute native array index.
    pub index: u32,
    /// Native product_name string; present empty values remain present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub product_name: Option<Box<str>>,
    /// Native role string; present empty values remain present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<Box<str>>,
    /// Published word for the role code, when the code is on openFDA's list.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role_label: Option<Box<str>>,
    /// Native indication string; present empty values remain present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub indication: Option<Box<str>>,
    /// Native administration_route string; present empty values remain present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub administration_route: Option<Box<str>>,
    /// Native authorization_number string; present empty values remain present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub authorization_number: Option<Box<str>>,
    /// Native batch_number string; present empty values remain present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub batch_number: Option<Box<str>>,
    /// Native cumulative_dose string; present empty values remain present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cumulative_dose: Option<Box<str>>,
    /// Native cumulative_dose_unit string; present empty values remain present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cumulative_dose_unit: Option<Box<str>>,
    /// Native dose_form string; present empty values remain present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dose_form: Option<Box<str>>,
    /// Native dosage_text string; present empty values remain present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dosage_text: Option<Box<str>>,
    /// Source end date date with original text when it cannot be checked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_date: Option<ReportDate>,
    /// Native end_date_format string; present empty values remain present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_date_format: Option<Box<str>>,
    /// Native dose_interval_definition string; present empty values remain present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dose_interval_definition: Option<Box<str>>,
    /// Native dose_interval_unit_number string; present empty values remain present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dose_interval_unit_number: Option<Box<str>>,
    /// Native readministration_result string; present empty values remain present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub readministration_result: Option<Box<str>>,
    /// Native separate_dose_count string; present empty values remain present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub separate_dose_count: Option<Box<str>>,
    /// Source start date date with original text when it cannot be checked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_date: Option<ReportDate>,
    /// Native start_date_format string; present empty values remain present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_date_format: Option<Box<str>>,
    /// Native structured_dose string; present empty values remain present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub structured_dose: Option<Box<str>>,
    /// Native structured_dose_unit string; present empty values remain present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub structured_dose_unit: Option<Box<str>>,
    /// Native treatment_duration string; present empty values remain present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub treatment_duration: Option<Box<str>>,
    /// Native treatment_duration_unit string; present empty values remain present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub treatment_duration_unit: Option<Box<str>>,
    /// Native action_taken string; present empty values remain present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action_taken: Option<Box<str>>,
    /// Published word for the action code, when the code is on openFDA's list.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action_taken_label: Option<Box<str>>,
    /// Native additional_information string; present empty values remain present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub additional_information: Option<Box<str>>,
    /// Sizes only; original lists live behind named pages.
    pub identity_counts: AdverseEventIdentityCounts,
    /// Coded fields whose present value is not on openFDA's published list; a field the source omitted is never listed.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub unmapped_codes: Box<[AdverseEventUnmappedCode]>,
}
/// Independent native reaction row without drug attribution.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct AdverseEventReaction {
    /// Absolute native reaction index.
    pub index: u32,
    /// Source term label without invented CURIE.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub term: Option<biodata::Concept>,
    /// Native vocabulary_version string; present empty values remain present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vocabulary_version: Option<Box<str>>,
    /// Native outcome string; present empty values remain present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outcome: Option<Box<str>>,
    /// Published word for the outcome code, when the code is on openFDA's list.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outcome_label: Option<Box<str>>,
    /// Coded fields whose present value is not on openFDA's published list; a field the source omitted is never listed.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub unmapped_codes: Box<[AdverseEventUnmappedCode]>,
}
/// Native device fields; administrative addresses are excluded.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct AdverseEventDevice {
    /// Absolute native device index.
    pub index: u32,
    /// Native sequence string; present empty values remain present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sequence: Option<Box<str>>,
    /// Native brand_name string; present empty values remain present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub brand_name: Option<Box<str>>,
    /// Native generic_name string; present empty values remain present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub generic_name: Option<Box<str>>,
    /// Native manufacturer string; present empty values remain present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub manufacturer: Option<Box<str>>,
    /// Native product_code string; present empty values remain present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub product_code: Option<Box<str>>,
    /// Native model string; present empty values remain present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<Box<str>>,
    /// Native catalog string; present empty values remain present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub catalog: Option<Box<str>>,
    /// Native udi_di string; present empty values remain present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub udi_di: Option<Box<str>>,
    /// Native udi_public string; present empty values remain present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub udi_public: Option<Box<str>>,
    /// Native lot_number string; present empty values remain present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lot_number: Option<Box<str>>,
    /// Native device_operator string; present empty values remain present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub device_operator: Option<Box<str>>,
    /// Native implant_flag string; present empty values remain present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub implant_flag: Option<Box<str>>,
    /// Source implanted date with original text when it cannot be checked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub implanted: Option<ReportDate>,
    /// Native removal_flag string; present empty values remain present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub removal_flag: Option<Box<str>>,
    /// Source removed date with original text when it cannot be checked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub removed: Option<ReportDate>,
    /// Native device_age_text string; present empty values remain present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub device_age_text: Option<Box<str>>,
    /// Source expiration date date with original text when it cannot be checked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expiration_date: Option<ReportDate>,
    /// Native availability string; present empty values remain present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub availability: Option<Box<str>>,
    /// Native manufacturer_evaluation string; present empty values remain present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub manufacturer_evaluation: Option<Box<str>>,
    /// Native device_event_id string; present empty values remain present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub device_event_id: Option<Box<str>>,
    /// Source received date with original text when it cannot be checked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub received: Option<ReportDate>,
    /// Native other_id string; present empty values remain present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub other_id: Option<Box<str>>,
    /// Native combination_product_flag string; present empty values remain present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub combination_product_flag: Option<Box<str>>,
    /// Native third_party_service_flag string; present empty values remain present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub third_party_service_flag: Option<Box<str>>,
}
/// Whole unchanged narrative row; oversized rows require a too-large Problem.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct AdverseEventNarrativeItem {
    /// Absolute native narrative index.
    pub index: u32,
    /// Native narrative_id string; present empty values remain present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub narrative_id: Option<Box<str>>,
    /// Native patient_sequence string; present empty values remain present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub patient_sequence: Option<Box<str>>,
    /// Native narrative text type code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub r#type: Option<Box<str>>,
    /// Unchanged complete source text; never silently truncated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<Box<str>>,
}
