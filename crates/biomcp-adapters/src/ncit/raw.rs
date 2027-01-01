//! Concept records as the EVS service writes them. A list is there only when it was asked for
//! and holds something.
use biomcp_fetch::{BadReply, Reply};
use serde::Deserialize;

/// What a concept is, by its semantic type.
pub(super) const GENE: &str = "Gene or Genome";
pub(super) const PROTEIN: &str = "Amino Acid, Peptide, or Protein";
const PRODUCT: &str = "Gene_Product_Encoded_By_Gene";

#[derive(Deserialize)]
pub(super) struct Search {
    total: u64,
    concepts: Option<Vec<Concept>>,
}
impl Reply for Search {
    fn check(&self) -> Result<(), BadReply> {
        let received = self.received();
        // An empty page of a match that has rows is no answer.
        if received > self.total || (received == 0 && self.total > 0) {
            return Err(BadReply);
        }
        Ok(())
    }
}
impl Search {
    /// NCI leaves the list out when nothing matches, and `check` refuses any other gap.
    fn received(&self) -> u64 {
        self.concepts.iter().flatten().count() as u64
    }
    pub(super) fn into_concepts(self) -> impl Iterator<Item = Concept> {
        self.concepts.into_iter().flatten()
    }
    /// Rows that match and are not in this reply.
    pub(super) fn missing(&self) -> u64 {
        self.total - self.received()
    }
}

#[derive(Deserialize)]
pub(super) struct Concept {
    pub code: biodata::NcitId,
    /// False for a retired concept.
    active: Option<bool>,
    synonyms: Option<Vec<Synonym>>,
    properties: Option<Vec<Property>>,
    roles: Option<Vec<Link>>,
}
#[derive(Deserialize)]
pub(super) struct Synonym {
    pub name: Box<str>,
    /// Who contributed the name.
    source: Option<Box<str>>,
}
#[derive(Deserialize)]
struct Property {
    #[serde(rename = "type")]
    kind: Box<str>,
    value: Option<Box<str>>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Link {
    #[serde(rename = "type")]
    kind: Box<str>,
    related_code: biodata::NcitId,
}

impl Concept {
    pub(super) fn retired(&self) -> bool {
        self.active == Some(false)
    }
    /// The values of one of the concept's properties.
    pub(super) fn property(&self, kind: &str) -> impl Iterator<Item = &str> {
        self.properties
            .iter()
            .flatten()
            .filter(move |p| p.kind.as_ref() == kind)
            .filter_map(|p| p.value.as_deref())
    }
    pub(super) fn is_gene_record(&self) -> bool {
        self.property("Semantic_Type").any(|value| value == GENE)
    }
    /// The names NCI itself gives; other contributors' names are theirs.
    pub(super) fn own_names(&self) -> impl Iterator<Item = &Synonym> {
        self.synonyms
            .iter()
            .flatten()
            .filter(|name| name.source.as_deref() == Some("NCI"))
    }
    /// The genes, and families of genes, that NCI says encode this protein.
    pub(super) fn encoded_by(&self) -> impl Iterator<Item = &biodata::NcitId> {
        self.roles
            .iter()
            .flatten()
            .filter(|role| role.kind.as_ref() == PRODUCT)
            .map(|role| &role.related_code)
    }
}
