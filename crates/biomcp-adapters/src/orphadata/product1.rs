//! Orphadata product 1's XML shape, decoded into one row per disorder.
use super::raw::{Availability, Label, Term, label, term};
use biomcp_decode::BadReply;
use serde::Deserialize;

#[derive(Deserialize)]
struct Jdbor {
    #[serde(rename = "@date")]
    date: String,
    #[serde(rename = "@version")]
    version: Option<String>,
    #[serde(rename = "Availability")]
    availability: Availability,
    #[serde(rename = "DisorderList")]
    disorders: Disorders,
}

#[derive(Deserialize)]
struct Disorders {
    #[serde(rename = "Disorder")]
    items: Option<Vec<Disorder>>,
}

#[derive(Deserialize)]
struct Disorder {
    #[serde(rename = "OrphaCode")]
    code: Option<Label>,
    #[serde(rename = "Name")]
    name: Option<Label>,
    #[serde(rename = "DisorderType")]
    disorder_type: Option<Term>,
    #[serde(rename = "ExternalReferenceList")]
    references: Option<References>,
}

#[derive(Deserialize)]
struct References {
    #[serde(rename = "ExternalReference")]
    items: Option<Vec<Reference>>,
}

#[derive(Deserialize)]
struct Reference {
    #[serde(rename = "Source")]
    source: Option<Label>,
    #[serde(rename = "Reference")]
    id: Option<Label>,
    #[serde(rename = "DisorderMappingRelation")]
    relation: Option<Term>,
}

/// Product 1 disorders in file order, each with its OMIM mappings; the public conversion and the
/// stored bundle rows share this decoding.
pub(super) fn natives(body: &[u8]) -> Result<Vec<super::mappings::Native>, BadReply> {
    let text = std::str::from_utf8(body).map_err(|_| BadReply)?;
    let document: Jdbor = quick_xml::de::from_str(text).map_err(|_| BadReply)?;
    document.availability.check()?;
    if document.date.trim().is_empty() {
        return Err(BadReply);
    }
    let disorders = document
        .disorders
        .items
        .filter(|rows| !rows.is_empty())
        .ok_or(BadReply)?;
    Ok(disorders
        .into_iter()
        .map(|disorder| {
            let omim = disorder
                .references
                .into_iter()
                .flat_map(|list| list.items.into_iter().flatten())
                .filter_map(|row| {
                    (label(row.source).as_deref() == Some("OMIM")).then(|| super::mappings::Omim {
                        id: label(row.id),
                        relation: term(row.relation),
                    })
                })
                .collect();
            super::mappings::Native {
                code: label(disorder.code),
                name: label(disorder.name),
                disorder_type: term(disorder.disorder_type),
                date: document.date.clone(),
                version: document.version.clone(),
                omim,
            }
        })
        .collect())
}
