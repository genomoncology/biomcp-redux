//! FDA-specific native details remain separate from the shared authorization event.
use biodata::Text;
pub use biodata::{
    DrugFdaIngredient, DrugFdaLatestSubmission, DrugFdaOriginalApproval, DrugFdaProduct,
    DrugFdaProperty,
};
use serde::{Deserialize, Serialize};
/// One application-owned submission: BioData's Drugs@FDA submission, the application documents
/// with letter text BioMCP read for a selected one, and the purpose a linked letter states.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DrugFdaSubmission {
    /// The submission as Drugs@FDA states it.
    #[serde(flatten)]
    pub submission: biodata::DrugFdaSubmission,
    /// Native documents; document dates remain separate from the submission status date.
    #[serde(default, skip_serializing_if = "biodata::absent_or_empty")]
    pub application_docs: Option<Box<[DrugFdaDocument]>>,
    /// Literal supplement purpose from its linked FDA letter; never a current-indication inference.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supplement_purpose: Option<DrugFdaSupplementPurpose>,
}
impl DrugFdaSubmission {
    /// A submission with no documents and no letter read.
    pub fn new(submission: biodata::DrugFdaSubmission) -> Self {
        Self {
            submission,
            application_docs: None,
            supplement_purpose: None,
        }
    }
}
impl std::ops::Deref for DrugFdaSubmission {
    type Target = biodata::DrugFdaSubmission;
    fn deref(&self) -> &Self::Target {
        &self.submission
    }
}
impl std::ops::DerefMut for DrugFdaSubmission {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.submission
    }
}
/// FDA-letter evidence for an efficacy supplement, independent of the current product label.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(tag = "state", rename_all = "kebab-case")]
pub enum DrugFdaSupplementPurpose {
    /// A complete source-stated purpose; may include several indications or other efficacy changes.
    Stated {
        /// The purpose the letter states, and the letter.
        #[serde(flatten)]
        purpose: biodata::DrugFdaLetterPurpose,
    },
    /// Missing evidence does not mean the supplement has no indication.
    Unavailable {
        /// What evidence is absent or could not be read.
        message: Box<str>,
        /// Selected native letter, when one was linked.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        document_id: Option<Text>,
        /// Selected native letter URL, when supplied.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        url: Option<Text>,
        /// Actual download failure, when a request failed.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        reason: Option<crate::Reason>,
    },
}
/// A native application document link, with embedded text only when its document ID is selected.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DrugFdaDocument {
    /// The document as Drugs@FDA links it.
    #[serde(flatten)]
    pub document: biodata::DrugFdaDocument,
    /// Bounded embedded letter text, present only when selected by document ID.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<crate::PdfText>,
}
impl std::ops::Deref for DrugFdaDocument {
    type Target = biodata::DrugFdaDocument;
    fn deref(&self) -> &Self::Target {
        &self.document
    }
}
impl std::ops::DerefMut for DrugFdaDocument {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.document
    }
}
/// One candidate application and its independent source-listed products.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DrugFdaCandidate {
    /// Exact application identifier, shared with the retained application identity.
    pub id: biodata::DrugId,
    /// Exact brand wording shared by every product; omitted for zero or differing brands.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(with = "Text"))]
    pub name: Option<Text>,
    /// Exact native application identity; no product has been selected.
    pub identity: super::DrugHeader,
    /// Complete native product candidates within this application.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub products: Box<[DrugFdaProduct]>,
    /// The submission with the latest status date; omitted when no submission is dated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub latest_submission: Option<DrugFdaLatestSubmission>,
    /// The earliest approved original (ORIG, status AP) submission; omitted when there is none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub original_approval: Option<DrugFdaOriginalApproval>,
}
/// A source-owned application page preserving complete product context and source order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DrugFdaPage {
    // Totals come before the rows (0939): an agent that reads only the start of a long reply
    // sees that the rows are one page of more.
    /// Native application total, independent of product count.
    pub total: u64,
    /// Native applications and products; a phrase match never establishes equivalence.
    #[serde(default)]
    pub items: Box<[DrugFdaCandidate]>,
    /// Native dataset last_updated date, independent of event dates and retrieval.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_updated: Option<crate::SourceUpdated>,
}
impl crate::ResponseBody for DrugFdaPage {
    const SCHEMA: &'static str = "biomcp.drug-fda-page/8";
    type Query = super::DrugSearch;
}
