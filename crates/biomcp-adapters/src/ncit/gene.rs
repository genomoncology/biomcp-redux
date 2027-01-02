//! The genes that NCI gives a name, each with the gene number that NCI's own record states.
use super::{
    CONCEPTS,
    keyed::{UNMARKED, asked, literals},
    raw::{Concept, GENE, PROTEIN, Records},
    search,
};
use biodata::NcitId;
use biomcp_fetch::{Arg, Input, Leg, Read, RequestError};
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
    /// Whether the name is the gene's protein's, and not only its record's: T is only the record's
    /// name of TBXT.
    pub protein: bool,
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
    let same = |own: &str| crate::hgnc::unmarked(own) == key;
    let encoded = encoded(concepts, same);
    carriers(concepts, same)
        .map(|concept| NamedGene {
            code: concept.code.clone(),
            hgnc: concept.property(HGNC).next().map(Into::into),
            ncbi: concept.property("EntrezGene_ID").next().map(Into::into),
            spelled: spelled.contains(&concept.code),
            protein: encoded.contains(&concept.code),
        })
        .collect()
}

fn has(concept: &Concept, same: impl Fn(&str) -> bool) -> bool {
    concept.own_names().any(|own| same(&own.name))
}

/// The genes of the proteins that have a name.
fn encoded(concepts: &[Concept], same: impl Fn(&str) -> bool) -> BTreeSet<&NcitId> {
    let proteins = concepts.iter().filter(|concept| has(concept, &same));
    proteins.flat_map(Concept::encoded_by).collect()
}

/// The genes that have a name themselves or by their protein.
fn carriers(concepts: &[Concept], same: impl Fn(&str) -> bool) -> impl Iterator<Item = &Concept> {
    // A family, such as "Kinase Family Gene", states no number.
    let numbered = |concept: &&Concept| concept.property(HGNC).next().is_some();
    let encoded = encoded(concepts, &same);
    concepts.iter().filter(move |concept| {
        has(concept, &same) && concept.is_gene_record()
            || numbered(concept) && encoded.contains(&concept.code)
    })
}

const HGNC: &str = "HGNC_ID";

/// What a marker's name means to NCI.
#[derive(Debug)]
pub enum Marker {
    /// HGNC's number of the one gene that every concept with the name leads to, or the numbers of
    /// the genes in the one group: BRCA is a group of two.
    Genes(BTreeSet<Box<str>>),
    /// Every name of the one concept that has the name and is no gene's, such as MSI-H.
    Concept(Vec<Box<str>>),
    /// Nothing, or several things: NCI gives eight concepts the word High.
    Unsettled,
}

/// Concepts that are read for one name. A name of so many is a word and no marker's.
const ROWS: u64 = 50;
/// FDA prints fewer genes than this, so no larger group is printed whole.
const GROUP: usize = 100;

/// The current concepts that NCI's exact-name search gives a name.
fn with_name(leg: &Leg<'_>, name: &str, include: &str) -> Result<Vec<Concept>, RequestError> {
    let key = crate::hgnc::unmarked(name);
    let same = |own: &str| crate::hgnc::unmarked(own) == key;
    let page = search(leg, name, ("match", include, ROWS))?;
    let current = page.into_concepts().filter(|concept| !concept.retired());
    Ok(current
        .filter(|concept| concept.names().any(same))
        .collect())
}

/// Whether NCI gives a name to one concept only.
pub fn named_once(leg: &Leg<'_>, name: &str) -> Result<bool, RequestError> {
    Ok(with_name(leg, name, "synonyms")?.len() == 1)
}

/// What a marker's name means to NCI, where NCI's own names count before a contributor's.
pub fn marker(leg: &Leg<'_>, name: &str) -> Result<Marker, RequestError> {
    let key = crate::hgnc::unmarked(name);
    let mut found = with_name(leg, name, "synonyms,properties,roles,parents,children")?;
    let own = |concept: &Concept| has(concept, |own| crate::hgnc::unmarked(own) == key);
    if found.iter().any(own) {
        found.retain(own);
    }
    let open = found
        .iter()
        .filter(|concept| concept.property(HGNC).next().is_none());
    let near = open.flat_map(|concept| links(concept).into_iter().skip(1).flatten());
    let list: BTreeSet<_> = near.map(ToString::to_string).collect();
    let list = list.into_iter().collect::<Vec<_>>().join(",");
    let params = [
        ("list", Arg::Text(&list)),
        ("include", Arg::Text("properties")),
    ];
    let linked = match list.as_str() {
        "" => Vec::new(),
        _ => {
            leg.call(&CONCEPTS, Input::Params(&params), Read::<Records>::json())?
                .value
                .0
        }
    };
    // A family of genes, such as "Receptor Gene", states no number.
    let genes = |concept: &Concept| {
        links(concept).into_iter().find_map(|codes| {
            let near = found.iter().chain(&linked).filter(|near| !near.retired());
            let near = near.filter(|near| codes.contains(&&near.code));
            let numbers: BTreeSet<Box<str>> = near
                .flat_map(|near| near.property(HGNC))
                .map(Into::into)
                .collect();
            (!numbers.is_empty()).then_some(numbers)
        })
    };
    let leads: BTreeSet<_> = found.iter().map(genes).collect();
    let mut leads = leads.into_iter();
    Ok(match (leads.next(), leads.next(), found.as_slice()) {
        (Some(Some(genes)), None, _) => Marker::Genes(genes),
        (Some(None), None, [one]) => Marker::Concept(one.names().map(Into::into).collect()),
        _ => Marker::Unsettled,
    })
}

/// Where NCI's record leads to a gene: itself, else the genes that encode the protein, else the
/// gene above a record such as a wild-type allele, else the genes of a group.
fn links(concept: &Concept) -> [Vec<&NcitId>; 4] {
    let above = concept.parents().filter(|_| concept.is_gene_record());
    let mut group: Vec<_> = concept.children().map(|child| &child.code).collect();
    if group.len() > GROUP {
        group.clear();
    }
    let above = above.map(|parent| &parent.code).collect();
    [
        vec![&concept.code],
        concept.encoded_by().collect(),
        above,
        group,
    ]
}
