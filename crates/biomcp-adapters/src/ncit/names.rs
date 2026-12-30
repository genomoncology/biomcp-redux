//! A drug by any of its names.
use super::search;
use biomcp_fetch::{Leg, RequestError};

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
