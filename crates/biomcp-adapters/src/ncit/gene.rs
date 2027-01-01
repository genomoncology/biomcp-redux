//! The genes that NCI gives a name, each with the gene number that NCI's own record states.
use super::{
    keyed::{UNMARKED, asked, literals},
    raw::{Concept, GENE, PROTEIN},
};
use biodata::NcitId;
use biomcp_fetch::{Leg, RequestError};
use std::collections::BTreeSet;

/// The gene that a protein's restriction `?r` names, wherever NCI's definition of `?p` nests it.
const ENCODED_BY: &str = "?p (rdfs:subClassOf|owl:equivalentClass)/\
    (owl:intersectionOf|owl:unionOf|rdf:rest|rdf:first)* ?r . \
    ?r owl:onProperty :R54 ; owl:someValuesFrom ?g . ?g :P369 ?h ; :NHC0 ?code";

/// A gene concept with the number that ties it to HGNC. NCI's "Gene" concepts state HGNC's
/// number, and its "wt Allele" concepts NCBI's. One that states neither proves nothing.
#[derive(Debug)]
pub struct NamedGene {
    /// The concept's code.
    pub code: NcitId,
    /// HGNC's number, such as `HGNC:11949`.
    pub hgnc: Option<Box<str>>,
    /// NCBI's gene number.
    pub ncbi: Option<Box<str>>,
    /// Whether NCI writes the name as asked, letter case aside: TSC-1, not TSC1.
    pub spelled: bool,
}

/// For each name, the genes whose record or protein has it in NCI, hyphens, spaces and letter case
/// aside, and whether an expired copy answered.
pub fn genes_named(
    leg: &Leg<'_>,
    names: &[&str],
) -> Result<(Vec<Vec<NamedGene>>, bool), RequestError> {
    let keys: Vec<_> = names
        .iter()
        .map(|name| crate::hgnc::unmarked(name))
        .collect();
    let query = format!(
        "SELECT DISTINCT ?code WHERE {{ VALUES ?t {{ \"{GENE}\" \"{PROTEIN}\" }} \
         ?p :P106 ?t ; {UNMARKED} VALUES ?k {{ {} }} \
         {{ ?p :NHC0 ?code }} UNION {{ {ENCODED_BY} }} }}",
        literals(&keys.iter().cloned().collect())
    );
    let (concepts, stale) = asked(leg, &query, "synonyms,properties,roles")?;
    let named = names.iter().map(|name| genes_of(&concepts, name));
    let named = named.collect();
    Ok((named, stale))
}

fn genes_of(concepts: &[Concept], name: &str) -> Vec<NamedGene> {
    let key = crate::hgnc::unmarked(name);
    let spelled: BTreeSet<_> = carriers(concepts, |own| own.eq_ignore_ascii_case(name))
        .map(|concept| &concept.code)
        .collect();
    carriers(concepts, |own| crate::hgnc::unmarked(own) == key)
        .map(|concept| stated(concept, spelled.contains(&concept.code)))
        .collect()
}

/// The genes that have a name themselves or by their protein.
fn carriers(concepts: &[Concept], same: impl Fn(&str) -> bool) -> impl Iterator<Item = &Concept> {
    let has = move |concept: &&Concept| concept.own_names().any(|own| same(&own.name));
    // A family, such as "Kinase Family Gene", states no number.
    let numbered = |concept: &&Concept| concept.property(HGNC).next().is_some();
    let encoded: BTreeSet<_> = concepts
        .iter()
        .filter(&has)
        .flat_map(Concept::encoded_by)
        .collect();
    concepts.iter().filter(move |concept| {
        has(concept) && concept.is_gene_record()
            || numbered(concept) && encoded.contains(&concept.code)
    })
}

const HGNC: &str = "HGNC_ID";

fn stated(concept: &Concept, spelled: bool) -> NamedGene {
    NamedGene {
        code: concept.code.clone(),
        hgnc: concept.property(HGNC).next().map(Into::into),
        ncbi: concept.property("EntrezGene_ID").next().map(Into::into),
        spelled,
    }
}
