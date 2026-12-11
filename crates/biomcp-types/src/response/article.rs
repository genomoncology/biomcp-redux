mod pdf;
mod terms;
pub use pdf::{ArticlePdfResult, PdfLink, PdfSaved};
pub use terms::license_terms;
mod supplement;
use crate::{ArticleSearch, ArticleSource, Pmid};
use biodata::ArticleCitation;
use biodata::{ArticleIdentity, Doi, EuropePmcId, Pmcid, SemanticScholarId};
pub use biodata::{ArticleSentence, CitationIntent, LitVarCandidate};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
pub use supplement::{
    ArticleSupplementResult, CellFragment, FirstSheetRow, SheetInfo, SheetRow, SupplementContent,
    SupplementFile, SupplementFileKind, Supplements, supplement_readable,
};
/// The key of a pool row: one checked identifier, the first present of its PMID, PMCID, DOI,
/// Europe PMC ID and Semantic Scholar paper ID, so one paper keeps one key across sources.
pub fn row_key(
    pmid: Option<Pmid>,
    pmcid: Option<Pmcid>,
    doi: Option<Doi>,
    europepmc_id: Option<EuropePmcId>,
    semantic_scholar_id: Option<SemanticScholarId>,
) -> Option<ArticleIdentity> {
    let identity = if pmid.is_some() {
        ArticleIdentity::new(None, pmid, None, None, None)
    } else if pmcid.is_some() {
        ArticleIdentity::new(None, None, None, pmcid, None)
    } else if doi.is_some() {
        ArticleIdentity::new(None, None, doi, None, None)
    } else if europepmc_id.is_some() {
        ArticleIdentity::new(europepmc_id, None, None, None, None)
    } else {
        ArticleIdentity::new(None, None, None, None, semantic_scholar_id)
    };
    identity.ok()
}
/// The key of a pool row found by its PMID.
pub fn pubmed_key(pmid: Pmid) -> Option<ArticleIdentity> {
    row_key(Some(pmid), None, None, None, None)
}
/// Why article text was withheld, with a public reading destination.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct WithheldArticleText {
    /// `disabled` when the use policy refuses the record's text; `unavailable`
    /// when its license could not be checked, so body text was left out.
    pub reason: crate::Reason,
    /// Public record where the caller can read the paper.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<crate::Text>,
}
/// One original pool position, including a summary hole.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct ArticleItem {
    /// The paper's preferred checked identifier when the provider supplies one: its PMID, else its
    /// PMCID, DOI, Europe PMC ID or Semantic Scholar paper ID, in that order.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    // Kept whatever `--fields` names, as the earlier identifier key was.
    #[cfg_attr(
        feature = "schema",
        schemars(with = "biodata::ArticleIdentity", extend("x-kept" = true))
    )]
    pub key: Option<biodata::ArticleIdentity>,
    /// The selected PMID, retained when summary mapping fails.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(with = "Pmid"))]
    pub pmid: Option<Pmid>,
    /// Native one-based source positions, disclosed only for multiple sources.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub found_by: BTreeMap<ArticleSource, u32>,
    /// iCite citing-paper count, only under citation ordering.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cited_by: Option<u64>,
    /// Open-access flag from `open_access_source`; the two sources define open access differently. Not a licence.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub open_access: Option<bool>,
    /// `pubmed`: in PubMed Central's open-access subset, per NCBI's filter; `europepmc`: Europe PMC's flag.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub open_access_source: Option<crate::Source>,
    /// True on a search row whose open-access flag was not checked or could not be read.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub open_access_not_checked: bool,
    /// License Europe PMC states for the paper, even when it is not open access.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub license: Option<biodata::License>,
    /// True on a search row whose licence was not checked; only the Europe PMC lookup reads licences.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub license_not_checked: bool,
    /// Record-owned text was not admitted under the current use policy.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text_withheld: Option<WithheldArticleText>,
    /// First matching sentence in LitSense2 provider order.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sentence: Option<ArticleSentence>,
    /// Citation intents in provider order; absent means not reported.
    #[serde(default, skip_serializing_if = "biodata::absent_or_empty")]
    pub intents: Option<Box<[CitationIntent]>>,
    /// Provider's influential flag; absent is distinct from false.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub influential: Option<bool>,
    /// Record-owned license of the citing paper that supplied context text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context_license: Option<biodata::License>,
    /// First citation context and the source's complete context count.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contexts: Option<crate::Capped<crate::Text>>,
    /// Citation metadata when accepted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub header: Option<ArticleCitation>,
}
/// A slice of the stored article source order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct ArticlePage {
    /// Original ordered items.
    #[serde(default)]
    pub items: Box<[ArticleItem]>,
    /// Nearby source candidates when an exact variant was not uniquely selected.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub candidates: Vec<LitVarCandidate>,
}
impl super::ResponseBody for ArticlePage {
    const SCHEMA: &'static str = "biomcp.article-page/12";
    type Query = ArticleSearch;
}

biodata::wire_enum! {
    /// How the papers of an edge pool are ordered.
    EdgeOrder {
        /// Most-cited papers first, by iCite `cited_by`; equal or missing counts keep iCite's order.
        MostCitedFirst => "most-cited-first",
        /// Semantic Scholar's own order, not sorted by BioMCP.
        SourceOrder => "source-order",
    }
}
/// A page of citing or referenced papers.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct ArticleEdgePage {
    /// How the pool is ordered: iCite pools list the most-cited papers first by each row's `cited_by`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<EdgeOrder>,
    /// Papers in the fixed edge pool.
    #[serde(default)]
    pub items: Box<[ArticleEdgeItem]>,
}
impl super::ResponseBody for ArticleEdgePage {
    const SCHEMA: &'static str = "biomcp.article-edges/13";
    type Query = crate::ArticleEdges;
}

/// Stored edge item shares checked identity and hydration with search items.
pub type ArticleEdgeItem = ArticleItem;

mod evidence;
pub use evidence::{
    ArticleEvidenceResult, ArticleRecommendations, CitationContexts, CitationParagraphs,
    EvidenceContext, EvidenceNotice, EvidenceParagraph,
};
