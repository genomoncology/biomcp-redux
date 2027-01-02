//! A drug or a marker by any of its names.
use super::search;
use biomcp_fetch::{Leg, RequestError};
use std::collections::BTreeSet;

/// Concepts that carry one name; more than a few is a word, not a drug's name.
const ROWS: u64 = 50;

/// The drugs that carry this name, spelled with a hyphen, a space or neither, each as a row.
pub fn drug_named(leg: &Leg<'_>, name: &str) -> Result<super::Listed, RequestError> {
    let page = search(
        leg,
        name,
        ("match", "synonyms,properties,associations", ROWS),
    )?;
    let mut found = super::Listed::of(&page);
    for concept in page.concepts() {
        found.note_version(concept);
        if !concept.is_drug() {
            continue;
        }
        if concept.retired() {
            found.retired += 1;
        } else {
            found.add(concept, Box::default());
        }
    }
    found.sort();
    Ok(found)
}

/// A concept that has a marker's name.
#[derive(Debug)]
pub struct Marker {
    /// Every name, whoever contributed it.
    pub names: Vec<Box<str>>,
    /// The names NCI itself gives.
    pub own: Vec<Box<str>>,
    /// Where NCI's record leads to genes, nearest first: itself, the genes that encode the
    /// protein, the gene above a record such as a wild-type allele, the genes of a group. NCI
    /// labels a gene with HGNC's symbol, as in "EGFR Gene": 6,520 of its 6,550 genes that state
    /// HGNC's number, and none with another gene's symbol (January 2, 2027).
    pub genes: [BTreeSet<Box<str>>; 4],
}

/// The concepts that NCI's exact-name search gives a name.
pub fn markers_named(leg: &Leg<'_>, name: &str) -> Result<Vec<Marker>, RequestError> {
    let include = "synonyms,properties,roles,parents,children";
    let page = search(leg, name, ("match", include, ROWS))?;
    let key = crate::hgnc::unmarked(name);
    let current = page.into_concepts().filter(|concept| !concept.retired());
    let found = current.filter(|concept| {
        let mut names = concept.names();
        names.any(|own| crate::hgnc::unmarked(own) == key)
    });
    Ok(found
        .map(|concept| {
            let above = concept.parents().filter(|_| concept.is_gene_record());
            Marker {
                names: concept.names().map(Into::into).collect(),
                own: concept.own_names().map(|own| own.name.clone()).collect(),
                genes: [
                    symbols([concept.name.as_ref()].into_iter()),
                    symbols(concept.encoders()),
                    symbols(above.map(|parent| parent.name.as_ref())),
                    symbols(concept.children().map(|child| child.name.as_ref())),
                ],
            }
        })
        .collect())
}

fn symbols<'c>(labels: impl Iterator<Item = &'c str>) -> BTreeSet<Box<str>> {
    labels
        .filter_map(|label| label.strip_suffix(" Gene"))
        .map(Into::into)
        .collect()
}
