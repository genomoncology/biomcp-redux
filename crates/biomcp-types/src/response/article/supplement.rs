use crate::{License, Pmcid, Section, Text};
pub use biodata::{SupplementFile, SupplementFileKind};
use serde::{Deserialize, Serialize};
/// Whether BioMCP's local reader parses files of this format.
pub fn supplement_readable(kind: SupplementFileKind) -> bool {
    matches!(
        kind,
        SupplementFileKind::Xlsx
            | SupplementFileKind::Csv
            | SupplementFileKind::Tsv
            | SupplementFileKind::Txt
    )
}
/// Available supplements with their owning article license.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct Supplements {
    /// Article license from the record.
    pub license: License,
    /// What `license` allows, in plain words from the Creative Commons deed or PMC's Copyright Notice.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub license_terms: Option<Text>,
    /// Exact JATS/record intersection.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub files: Box<[SupplementFile]>,
}
/// One original sparse row with its numbered first source row.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct SheetRow {
    /// Original sheet name.
    pub sheet: Text,
    /// Original one-based row number.
    pub row: u32,
    /// First original row, including empty cells; never inferred column headings.
    pub first_row: FirstSheetRow,
    /// This row's cells, including empty cells before populated columns.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub cells: Box<[String]>,
    /// Sparse source cell fragment when the complete row exceeds the output bound.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fragment: Option<CellFragment>,
}
/// The first original row without interpreting its cells as column headings.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct FirstSheetRow {
    /// Original one-based row number.
    pub row: u32,
    /// Original cells, empty when represented by cell fragments.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub cells: Box<[String]>,
}
/// A bounded portion of one original first-row or selected-row cell.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct CellFragment {
    /// Whether the cell belongs to the first source row.
    pub first_row: bool,
    /// Original one-based column.
    pub column: u32,
    /// Unicode character offset within this cell.
    pub offset: u32,
    /// Original cell text at this offset.
    pub text: String,
}
/// Source sheet with its maximum original row number.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct SheetInfo {
    /// Sheet name.
    pub name: Text,
    /// Last original row number, preserving gaps.
    pub rows: u32,
}
/// Downloaded bounded file contents or an unsupported format's original URL.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct SupplementContent {
    /// Explicit original-byte save receipt.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub saved: Option<crate::ArticleSaved>,
    /// Article license.
    pub license: License,
    /// Hash of the original downloaded bytes; absent when no download occurred.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sha256: Option<Text>,
    /// Unsupported file URL, returned without downloading it.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("format" = "uri")))]
    pub url: Option<Text>,
    /// Typed unsupported reason.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<crate::Reason>,
    /// Original sheet dimensions.
    #[serde(skip_serializing_if = "biodata::absent_or_empty")]
    pub sheets: Option<Box<[SheetInfo]>>,
    /// Selected original rows.
    #[serde(skip_serializing_if = "biodata::absent_or_empty")]
    pub rows: Option<Box<[SheetRow]>>,
    /// Explicit absence of matching text from the returned search page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search_message: Option<String>,
    /// Explicit variant spellings searched.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub forms: Option<[String; 4]>,
}
/// One supplement reader answer.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct ArticleSupplementResult {
    /// Resolved PMC identity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pmcid: Option<Pmcid>,
    /// Independently licensed supplement content.
    pub content: Section<SupplementContent>,
}
impl super::super::ResponseBody for ArticleSupplementResult {
    const SCHEMA: &'static str = "biomcp.article-supplement/8";
    type Query = crate::ArticleSupplement;
}
