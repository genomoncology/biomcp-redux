use crate::{Capped, Text};
use biodata::MeshHeading;
use serde::{Deserialize, Serialize};
/// Index terms and author identities supplied by this article's EFetch citation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct Indexing {
    /// MeSH headings in source order.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub mesh: Box<[MeshHeading]>,
    /// Author keywords in source order.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub keywords: Box<[Text]>,
    /// First ten author affiliations and the complete count.
    pub affiliations: Capped<Text>,
    /// Author ORCID identifiers, as supplied by the source.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub orcids: Box<[Text]>,
}
