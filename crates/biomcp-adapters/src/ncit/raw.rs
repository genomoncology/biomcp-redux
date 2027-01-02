//! Concept records as the EVS service writes them. A list is there only when it was asked for
//! and holds something.
use biomcp_fetch::{BadReply, Reply};
use serde::Deserialize;

/// What a concept is, by its semantic type.
pub(super) const GENE: &str = "Gene or Genome";
pub(super) const PROTEIN: &str = "Amino Acid, Peptide, or Protein";
pub(super) const DRUG: &str = "Pharmacologic Substance";
const CLASS: &str = "Chemical Viewed Functionally";
const ALTERED: &str = "Cell or Molecular Dysfunction";
const TARGET: &str = "Has_Target";
const PRODUCT: &str = "Gene_Product_Encoded_By_Gene";
const MEASURES: &str = "Related_To_Genetic_Biomarker";

#[derive(Deserialize)]
pub(super) struct Search {
    pub total: u64,
    concepts: Option<Vec<Concept>>,
}
impl Reply for Search {
    fn check(&self) -> Result<(), BadReply> {
        let received = self.concepts().len() as u64;
        // An empty page of a match that has rows is no answer.
        if received > self.total || (received == 0 && self.total > 0) {
            return Err(BadReply);
        }
        Ok(())
    }
}
impl Search {
    /// The rows. NCI leaves the list out when nothing matches, and `check` refuses any other gap.
    pub(super) fn concepts(&self) -> &[Concept] {
        match &self.concepts {
            Some(concepts) => concepts,
            None => &[],
        }
    }
    pub(super) fn into_concepts(self) -> impl Iterator<Item = Concept> {
        self.concepts.into_iter().flatten()
    }
    /// Rows that match and are not in this reply.
    pub(super) fn missing(&self) -> u64 {
        self.total - self.concepts().len() as u64
    }
}
/// The records of a list request.
#[derive(Deserialize)]
#[serde(transparent)]
pub(super) struct Records(pub Vec<Concept>);
impl Reply for Records {
    fn check(&self) -> Result<(), BadReply> {
        Ok(())
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Concept {
    pub code: biodata::NcitId,
    pub name: Box<str>,
    pub version: Option<Box<str>>,
    /// False for a retired concept.
    pub active: Option<bool>,
    synonyms: Option<Vec<Synonym>>,
    properties: Option<Vec<Property>>,
    parents: Option<Vec<Related>>,
    children: Option<Vec<Related>>,
    associations: Option<Vec<Link>>,
    inverse_associations: Option<Vec<Link>>,
    inverse_roles: Option<Vec<Link>>,
    roles: Option<Vec<Link>>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Synonym {
    pub name: Box<str>,
    /// PT preferred, CN code name, BR and FB brands, SY synonym, AB abbreviation.
    pub term_type: Option<Box<str>>,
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
pub(super) struct Related {
    pub code: biodata::NcitId,
    pub name: Box<str>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Link {
    #[serde(rename = "type")]
    kind: Box<str>,
    pub related_code: biodata::NcitId,
    pub related_name: Box<str>,
}

impl Concept {
    pub(super) fn parents(&self) -> impl Iterator<Item = &Related> {
        self.parents.iter().flatten()
    }
    pub(super) fn children(&self) -> impl Iterator<Item = &Related> {
        self.children.iter().flatten()
    }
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
    fn is(&self, semantic: &str) -> bool {
        self.property("Semantic_Type")
            .any(|value| value == semantic)
    }
    pub(super) fn is_gene_record(&self) -> bool {
        self.is(GENE)
    }
    pub(super) fn is_drug(&self) -> bool {
        self.is(DRUG)
    }
    pub(super) fn is_class(&self) -> bool {
        self.is(CLASS)
    }
    /// A mutation or another altered form of a gene or protein.
    pub(super) fn is_altered(&self) -> bool {
        self.is(ALTERED)
    }
    pub(super) fn is_gene(&self) -> bool {
        self.name.ends_with(" Gene")
    }
    pub(super) fn is_gene_of(&self, symbol: &str) -> bool {
        let gene = self.name.strip_suffix(" Gene");
        gene.is_some_and(|name| name.eq_ignore_ascii_case(symbol))
    }
    /// The names NCI itself gives; other contributors' names are theirs.
    pub(super) fn own_names(&self) -> impl Iterator<Item = &Synonym> {
        self.synonyms
            .iter()
            .flatten()
            .filter(|name| name.source.as_deref() == Some("NCI"))
    }
    /// Every name the concept has, whoever contributed it.
    pub(super) fn all_names(&self) -> impl Iterator<Item = &str> {
        self.synonyms.iter().flatten().map(|own| own.name.as_ref())
    }
    /// Whether NCI or FDA itself calls the concept so; case, spaces and hyphens aside.
    pub(super) fn gives(&self, name: &str) -> bool {
        self.synonyms.iter().flatten().any(|own| {
            matches!(own.source.as_deref(), Some("NCI" | "FDA"))
                && biomcp_types::DrugNameMatch::same_identity(&own.name, name)
        })
    }
    /// An exact preferred term from the NCI Dictionary of Cancer Terms.
    pub(super) fn glossary_term(&self, name: &str) -> bool {
        self.synonyms.iter().flatten().any(|term| {
            term.source.as_deref() == Some("NCI-GLOSS")
                && term.term_type.as_deref() == Some("PT")
                && term.name.eq_ignore_ascii_case(name)
        })
    }
    /// The drugs whose target field names this concept.
    pub(super) fn targeted_by(&self) -> impl Iterator<Item = &Link> {
        targets(self.inverse_associations.as_ref())
    }
    /// The proteins that NCI links to this gene.
    pub(super) fn products(&self) -> impl Iterator<Item = &biodata::NcitId> {
        encoded(self.inverse_roles.as_ref())
    }
    /// The genes, and families of genes, that NCI says encode this protein.
    pub(super) fn encoded_by(&self) -> impl Iterator<Item = &biodata::NcitId> {
        encoded(self.roles.as_ref())
    }
    /// The genes that NCI says a measurement is of.
    pub(super) fn measured_genes(&self) -> impl Iterator<Item = &biodata::NcitId> {
        let links = self.associations.iter().flatten();
        links
            .filter(|link| link.kind.as_ref() == MEASURES)
            .map(|link| &link.related_code)
    }
    /// The concepts in this drug's target field.
    pub(super) fn targets(&self) -> impl Iterator<Item = &Link> {
        targets(self.associations.as_ref())
    }
}
fn encoded(roles: Option<&Vec<Link>>) -> impl Iterator<Item = &biodata::NcitId> {
    roles
        .into_iter()
        .flatten()
        .filter(|role| role.kind.as_ref() == PRODUCT)
        .map(|role| &role.related_code)
}
/// NCI leaves the list out when the concept has no such link.
fn targets(links: Option<&Vec<Link>>) -> impl Iterator<Item = &Link> {
    links
        .into_iter()
        .flatten()
        .filter(|link| link.kind.as_ref() == TARGET)
}
