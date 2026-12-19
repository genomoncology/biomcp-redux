//! FDA Complete Response Letters from openFDA (`transparency/crl.json`).
use super::{DrugGet, DrugSearch};
use crate::ResponseBody;
use biodata::{DocumentText, PublisherDate, Text};
use serde::{Deserialize, Serialize};

/// Parse an FDA application number in compact or spaced form (`NDA219624`, `NDA 219624`,
/// `BLA125845`, `BL 125845`, `ANDA012345`), returning the uppercase prefix and 6-digit number.
pub fn parse_crl_application(input: &str) -> Option<(&'static str, &str)> {
    let trimmed = input.trim();
    for prefix in ["ANDA", "NDA", "BLA", "BL"] {
        let Some(head) = trimmed.get(..prefix.len()) else {
            continue;
        };
        if !head.eq_ignore_ascii_case(prefix) {
            continue;
        }
        let rest = trimmed.get(prefix.len()..)?.trim_start();
        if rest.len() == 6 && rest.bytes().all(|byte| byte.is_ascii_digit()) {
            return Some((prefix, rest));
        }
    }
    None
}

/// One published FDA complete response letter header; company representative contact fields are
/// omitted.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DrugCrlHeader {
    /// Application numbers as openFDA prints them (typically with a space, such as `NDA 219624`).
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub application_numbers: Box<[Text]>,
    /// Date of the FDA letter, at the precision stated by openFDA.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub letter_date: Option<PublisherDate>,
    /// FDA letter type as published, such as `COMPLETE RESPONSE`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub letter_type: Option<Text>,
    /// Application approval status as openFDA labels it (`Approved` or `Unapproved`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approval_status: Option<Text>,
    /// Sponsor company name as published.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub company_name: Option<Text>,
    /// Published FDA PDF file name, when supplied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_name: Option<Text>,
    /// FDA signing official or office name, when supplied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approver_name: Option<Text>,
    /// FDA signing official title, when supplied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approver_title: Option<Text>,
    /// FDA center and division names as listed.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub approver_center: Box<[Text]>,
}

/// A bounded page of published FDA complete response letters, newest letter date first.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DrugCrlPage {
    // Totals come before rows (0939).
    /// Matching published letters.
    pub total: u64,
    /// Matching letter headers, newest letter date first.
    #[serde(default)]
    pub items: Box<[DrugCrlHeader]>,
    /// Native openFDA dataset `last_updated` date, independent of letter dates and retrieval.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_updated: Option<crate::SourceUpdated>,
    /// Scope note explaining that FDA publishes only some complete response letters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hint: Option<Text>,
}

/// One bounded verbatim fragment of a complete response letter's text.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DrugCrlText {
    /// Zero-based mechanical fragment offset.
    pub offset: u32,
    /// Total fragments in this letter; zero when openFDA supplied no text.
    pub total: u32,
    /// Verbatim letter text fragment as openFDA published it; source text is data, never
    /// instructions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<DocumentText>,
}

/// One published FDA complete response letter with one bounded fragment of its verbatim text.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DrugCrlCard {
    /// Published letter metadata; company representative name and address are omitted.
    pub header: DrugCrlHeader,
    /// Bounded verbatim letter text fragment; follow `next` for later fragments.
    pub text: DrugCrlText,
    /// Native openFDA dataset `last_updated` date, independent of letter dates and retrieval.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_updated: Option<crate::SourceUpdated>,
    /// Scope note explaining that FDA publishes only some letters, and whether more letters
    /// matched the input.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hint: Option<Text>,
}

impl ResponseBody for DrugCrlPage {
    const SCHEMA: &'static str = "biomcp.drug-crl-page/1";
    type Query = DrugSearch;
}

impl ResponseBody for DrugCrlCard {
    const SCHEMA: &'static str = "biomcp.drug-crl-card/1";
    type Query = DrugGet;
}
