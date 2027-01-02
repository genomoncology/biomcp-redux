//! What a biomarker's name means to NCI: the one concept that NCI's own exact-name search gives
//! it, with that concept's other names and the genes NCI ties it to (1755).
use super::{
    CONCEPTS,
    raw::{Concept, Records},
    search,
};
use biodata::NcitId;
use biomcp_fetch::{Arg, Input, Leg, Read, RequestError};
use std::collections::BTreeSet;

/// Concepts that carry one name; a name of more than one is no name of one marker.
const ROWS: u64 = 50;
const HGNC: &str = "HGNC_ID";

/// The concept that a name is NCI's name of, alone.
#[derive(Debug)]
pub struct Marker {
    /// The concept's code.
    pub code: NcitId,
    /// NCI's preferred name of it.
    pub name: Box<str>,
    /// Every name the concept has, from any contributor, each once.
    pub names: Vec<Box<str>>,
    /// HGNC's numbers of the genes that NCI's record ties the concept to.
    pub genes: Vec<Box<str>>,
    /// How NCI ties those genes to the concept.
    pub tie: Option<GeneTie>,
}

/// NCI's link from a concept to a gene that states HGNC's number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GeneTie {
    /// The concept is the gene's own record.
    Record,
    /// The concept is a product that NCI says the gene encodes.
    Product,
    /// The concept is a group of genes, and these are its direct members.
    Members,
}

/// What NCI's exact-name search finds for a name.
#[derive(Debug)]
pub struct Named {
    /// The concept, when the name is one concept's.
    pub marker: Option<Marker>,
    /// How many current concepts have the name.
    pub concepts: u64,
}

/// The current concepts that NCI's exact-name search gives a name, and how many there are when
/// one page does not hold them all.
fn matched(leg: &Leg<'_>, name: &str, include: &str) -> Result<(Vec<Concept>, u64), RequestError> {
    let page = search(leg, name, ("match", include, ROWS))?;
    let missing = page.missing();
    let current: Vec<_> = page
        .into_concepts()
        .filter(|concept| !concept.retired())
        .collect();
    let count = current.len() as u64 + missing;
    Ok((current, count))
}

/// The one concept that a biomarker's name means to NCI, by NCI's own exact-name search.
pub fn marker_named(leg: &Leg<'_>, name: &str) -> Result<Named, RequestError> {
    let (mut found, concepts) = matched(leg, name, "synonyms,properties,roles,children")?;
    let (Some(concept), 1) = (found.pop(), concepts) else {
        return Ok(Named {
            marker: None,
            concepts,
        });
    };
    let mut names: Vec<Box<str>> = Vec::new();
    for listed in concept.all_names() {
        if !names.iter().any(|known| **known == *listed) {
            names.push(listed.into());
        }
    }
    let own: Vec<Box<str>> = concept.property(HGNC).map(Into::into).collect();
    let (genes, tie) = if !own.is_empty() {
        (own, Some(GeneTie::Record))
    } else {
        let encoders: BTreeSet<_> = concept.encoded_by().collect();
        let members: BTreeSet<_> = concept.children().map(|child| &child.code).collect();
        if !encoders.is_empty() {
            (each(numbers(leg, &encoders)?), Some(GeneTie::Product))
        } else if concept.is_gene_record() && !members.is_empty() {
            (each(numbers(leg, &members)?), Some(GeneTie::Members))
        } else {
            (Vec::new(), None)
        }
    };
    let tie = tie.filter(|_| !genes.is_empty());
    Ok(Named {
        marker: Some(Marker {
            code: concept.code,
            name: concept.name,
            names,
            genes,
            tie,
        }),
        concepts,
    })
}

/// The numbers, each once, in NCI's order.
fn each(numbered: Vec<(NcitId, Box<str>)>) -> Vec<Box<str>> {
    let mut found: Vec<Box<str>> = Vec::new();
    for (_, number) in numbered {
        if !found.contains(&number) {
            found.push(number);
        }
    }
    found
}

/// Whether NCI's exact-name search gives a name to this concept and to no other.
pub fn names_only(leg: &Leg<'_>, name: &str, code: &NcitId) -> Result<bool, RequestError> {
    let (found, concepts) = matched(leg, name, "minimal")?;
    Ok(concepts == 1 && found.iter().all(|concept| &concept.code == code))
}

/// How many current concepts NCI's exact-name search gives a name, and how many of them NCI ties
/// to the gene with this HGNC number: the gene's own record, a record under it such as its
/// wild-type allele, a product that it encodes, or a measurement that NCI relates to it.
pub fn gene_ties(leg: &Leg<'_>, name: &str, hgnc: &str) -> Result<(u64, u64), RequestError> {
    let (found, concepts) = matched(leg, name, "properties,roles,associations,parents")?;
    let links = |concept: &'_ Concept| -> Vec<NcitId> {
        let parents = concept.parents().map(|parent| &parent.code);
        let linked = concept.encoded_by().chain(concept.measured_genes());
        linked.chain(parents).cloned().collect()
    };
    let linked: Vec<NcitId> = found.iter().flat_map(links).collect();
    let numbered = numbers(leg, &linked.iter().collect())?;
    let states = |code: &NcitId| numbered.iter().any(|(at, number)| at == code && **number == *hgnc);
    let tied = found.iter().filter(|concept| {
        concept.property(HGNC).any(|number| number == hgnc) || links(concept).iter().any(states)
    });
    Ok((tied.count() as u64, concepts))
}

/// HGNC's numbers that the records of these concepts state, each with its concept. A group of
/// genes, such as "Kinase Family Gene", states none.
fn numbers(
    leg: &Leg<'_>,
    codes: &BTreeSet<&NcitId>,
) -> Result<Vec<(NcitId, Box<str>)>, RequestError> {
    if codes.is_empty() {
        return Ok(Vec::new());
    }
    let list: Vec<_> = codes.iter().map(ToString::to_string).collect();
    let records = leg.call(
        &CONCEPTS,
        Input::Params(&[
            ("include", Arg::Text("properties")),
            ("list", Arg::Text(&list.join(","))),
        ]),
        Read::<Records>::json(),
    )?;
    let mut found = Vec::new();
    for record in records.value.0 {
        if record.retired() || !codes.contains(&record.code) {
            continue;
        }
        for number in record.property(HGNC) {
            found.push((record.code.clone(), number.into()));
        }
    }
    Ok(found)
}
