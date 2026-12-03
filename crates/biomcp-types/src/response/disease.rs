use crate::{
    ComponentLabel, DiseaseGet, DiseaseOntology, DiseaseSearch, DiseaseSection, ResponseBody,
};
use biodata::{
    Attribution, Curie, DiseaseAssociation, DiseaseRelation, DiseaseStatistic, DiseaseSynonym, Text,
};
use serde::{Deserialize, Serialize};
/// A disease identity whose optional display label never determines record admission.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DiseaseConcept {
    /// Source-stated exact identifier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<Curie>,
    /// Native display label when supplied and valid.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(with = "Text"))]
    pub label: Option<Text>,
}
/// One source candidate without a selected identity.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DiseaseHeader {
    /// Native concept and optional exact ID.
    pub concept: DiseaseConcept,
    /// The explicit queried ontology.
    pub ontology: DiseaseOntology,
    /// Publisher obsolete flag when supplied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub obsolete: Option<bool>,
    /// Source record and version.
    pub attribution: Attribution,
}
/// Exact identity and available pages without hidden enrichment.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DiseaseCard {
    /// Exact requested identifier.
    pub requested_id: Curie,
    /// Actual returned identifier.
    pub returned_id: Curie,
    /// Native relation proving a source-accepted alternate identifier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alias: Option<DiseaseRelation>,
    /// Native identity and complete primary label.
    pub concept: DiseaseConcept,
    /// Complete source definition when supplied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub definition: Option<Text>,
    /// Orphadata disorder type when supplied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(with = "Text"))]
    pub disorder_type: Option<Text>,
    /// Publisher obsolete flag.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub obsolete: Option<bool>,
    /// Publisher alternatives, never an automatic replacement.
    #[serde(default, skip_serializing_if = "biodata::absent_or_empty")]
    pub consider: Option<Box<[Curie]>>,
    /// Publisher explicit replacement identifiers; null preserves no native replacement.
    #[serde(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replaced_by: Option<Box<[Curie]>>,
    /// Publisher record and version.
    pub attribution: Attribution,
    /// Available named sections.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub sections: Box<[DiseaseSection]>,
    /// Applicable component terms.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub components: Box<[ComponentLabel]>,
}
impl ResponseBody for DiseaseCard {
    const SCHEMA: &'static str = "biomcp.disease-card/7";
    type Query = DiseaseGet;
}
/// One publisher catalog site, independent of ontology identities.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DiseaseSite {
    /// Native publisher site code.
    pub code: Text,
    /// Complete publisher site label.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<Text>,
    /// Publisher active-state flag.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
}
/// One native association and the component terms governing that row.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DiseaseAssociationItem {
    /// Complete neutral association, including requested and actual endpoints.
    pub association: DiseaseAssociation,
    /// Independently attributed annotation components for this row.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub components: Box<[ComponentLabel]>,
}
/// One synonym text, stated by its first source row and by any other rows listed with it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DiseaseSynonymItem {
    /// The first source row stating this text, with its own scope and record.
    #[serde(flatten)]
    pub synonym: DiseaseSynonym,
    /// Other source rows stating the same text, ignoring letter case, each with its own spelling, scope and record.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub also_stated_by: Box<[DiseaseSynonym]>,
}
impl From<DiseaseSynonym> for DiseaseSynonymItem {
    fn from(synonym: DiseaseSynonym) -> Self {
        Self {
            synonym,
            also_stated_by: Box::default(),
        }
    }
}

/// One Orphanet epidemiology estimate exactly as Orphadata publishes it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct OrphanetPrevalence {
    /// Publisher estimate identifier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<Text>,
    /// Estimate type, such as point prevalence, prevalence at birth, annual incidence or cases/families.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<Text>,
    /// Whether the publisher gives a value and class, a class only, or counted cases or families.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub qualification: Option<Text>,
    /// Publisher prevalence class, such as `1-9 / 100 000`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub class: Option<Text>,
    /// Publisher mean value as written: per 100,000 people for a value-and-class estimate, a count for
    /// cases or families. Omitted for a class-only estimate, where the file writes 0.0.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<Text>,
    /// Geographic area of the estimate.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub geography: Option<Text>,
    /// Publisher source text, such as `15108197[PMID]` or `[EXPERT]`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<Text>,
    /// PubMed identifiers written in the source text.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub pmids: Box<[Text]>,
    /// Publisher validation status.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub validation: Option<Text>,
}
/// One Orphanet disorder's epidemiology and natural history from the synchronized Orphadata files.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct OrphanetEpidemiology {
    /// Orphanet disorder as `Orphanet:<ORPHAcode>`.
    pub id: Curie,
    /// Publisher disorder name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<Text>,
    /// Publisher disorder type, such as disease or malformation syndrome.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disorder_type: Option<Text>,
    /// Prevalence and incidence estimates in file order.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub prevalence: Box<[OrphanetPrevalence]>,
    /// Average ages of onset in file order.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub onset: Box<[Text]>,
    /// Types of inheritance in file order.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub inheritance: Box<[Text]>,
    /// Orphadata record. When exports share a known version, the primary export's date is retained.
    pub attribution: Attribution,
    /// The version and release date of each export that contributed to this item.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub export_attributions: Option<OrphadataExportAttributions>,
    /// Statement Orphanet's legal notice asks every result from its data to carry.
    pub notice: Box<str>,
}

/// Publisher attribution for each contributing Orphadata export.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct OrphadataExportAttributions {
    /// Provenance of the prevalence and incidence estimates.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prevalence: Option<Attribution>,
    /// Provenance of ages of onset and types of inheritance.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub onset_and_inheritance: Option<Attribution>,
}

page!(
    disease,
    DiseasePage,
    DiseaseHeader,
    DiseaseSearch,
    "biomcp.disease-page/6",
    "One source-ordered disease candidate page."
);
page!(
    disease,
    DiseaseSynonyms,
    DiseaseSynonymItem,
    DiseaseGet,
    "biomcp.disease-synonyms/6",
    "One publisher synonym page with scope and language."
);
/// One publisher cross-reference and its available outbound target.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct DiseaseXrefItem {
    /// Native relation and its attribution.
    #[serde(flatten)]
    pub relation: DiseaseRelation,
    /// Publisher-supplied HTTP(S) target, copied as supplied. Its destination is unverified.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_url: Option<Text>,
}

impl From<DiseaseRelation> for DiseaseXrefItem {
    fn from(relation: DiseaseRelation) -> Self {
        Self {
            relation,
            target_url: None,
        }
    }
}

page!(
    disease,
    DiseaseXrefs,
    DiseaseXrefItem,
    DiseaseGet,
    "biomcp.disease-xrefs/6",
    "Native cross-reference predicates without equivalence promotion."
);
page!(
    disease,
    DiseaseHierarchy,
    DiseaseRelation,
    DiseaseGet,
    "biomcp.disease-hierarchy/6",
    "Native parent relations with both endpoints."
);
page!(
disease,
DiseaseGenes,
DiseaseAssociationItem,
DiseaseGet,
"biomcp.disease-genes/10",
"Native association rows, not a unique-gene count.",
[
        /// Original response retrieval Unix seconds, independent of local delivery.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub fetched: Option<u64>,
    ]
);
page!(
disease,
DiseasePhenotypes,
DiseaseAssociationItem,
DiseaseGet,
"biomcp.disease-phenotypes/10",
"Native phenotype association rows without diagnostic inference.",
[
        /// Original response retrieval Unix seconds, independent of local delivery.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub fetched: Option<u64>,
    ]
);
page!(
disease,
DiseaseSites,
DiseaseSite,
DiseaseSearch,
"biomcp.disease-sites/7",
"Publisher site catalog without an ontology-to-site mapping.",
[
        /// Original response retrieval time in Unix seconds, distinct from publisher version/date.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub fetched: Option<u64>,
        /// Publisher labels for required dataset, incidence-period and survival-interval choices.
        #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
        pub selectors: Box<[biodata::StatisticSelector]>,
    ]
);
page!(
disease,
DiseaseIncidence,
DiseaseStatistic,
DiseaseGet,
"biomcp.disease-incidence/8",
"Native incidence rows preserving requested and returned dimensions.",
[
        /// Original response retrieval time in Unix seconds, distinct from dataset publication.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub fetched: Option<u64>,
    ]
);
page!(
disease,
DiseaseSurvival,
DiseaseStatistic,
DiseaseGet,
"biomcp.disease-survival/8",
"Native annual survival rows with separate observed and modeled values.",
[
        /// Original response retrieval time in Unix seconds, distinct from dataset publication.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub fetched: Option<u64>,
    ]
);
page!(
disease,
DiseasePrevalence,
OrphanetEpidemiology,
DiseaseGet,
"biomcp.disease-prevalence/2",
"Orphanet epidemiology for each linked Orphanet disorder, without pooling or ranking estimates.",
[
        /// Orphanet links of a MONDO or DOID concept; empty when an Orphanet code was requested.
        #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
        pub links: Box<[DiseaseRelation]>,
    ]
);
