//! Orphanet-to-OMIM relations as published in Orphadata product 1.
use super::raw::{Availability, Label, Term, label, term};
use crate::mapped::Problems;
use biodata::{Attribution, Curie, Disease, DiseaseConcept};
use biomcp_decode::BadReply;
use serde::{Deserialize, Serialize};

/// Product 1's path on the Orphadata host.
const PATH: &str = "/data/xml/en_product1.xml";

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

#[derive(Debug, Deserialize, Serialize)]
struct Native {
    code: Option<String>,
    name: Option<String>,
    disorder_type: Option<String>,
    date: String,
    version: Option<String>,
    omim: Vec<Omim>,
}

#[derive(Debug, Deserialize, Serialize)]
struct Omim {
    id: Option<String>,
    relation: Option<String>,
}

/// Product 1 disorders in file order, each with its OMIM mappings; the public conversion and the
/// stored bundle rows share this decoding.
fn natives(body: &[u8]) -> Result<Vec<Native>, BadReply> {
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
                    (label(row.source).as_deref() == Some("OMIM")).then(|| Omim {
                        id: label(row.id),
                        relation: term(row.relation),
                    })
                })
                .collect();
            Native {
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

/// Turn a saved Orphadata product 1 file (`/data/xml/en_product1.xml`) into the BioData disease
/// each disorder with an ORPHA code states, in file order, with no network. BioMCP's Orphadata
/// disease card maps each stored disorder the same way.
pub fn to_diseases(reply: &[u8]) -> Result<Vec<Disease>, crate::ConvertError> {
    Ok(natives(reply)?
        .iter()
        .filter_map(|row| {
            let code = row.code.as_deref().filter(|code| digits(code))?;
            let id: Curie = format!("ORPHA:{code}").parse().ok()?;
            let mut cx = Problems {
                source: biomcp_types::Source::Orphadata,
                record: crate::mapped::record(&id),
                list: Vec::new(),
            };
            Some(row.disease(id, &mut cx))
        })
        .collect())
}

#[cfg(feature = "fetch")]
impl Row for Native {
    const REQUIRE_ACCEPTED_ROWS: bool = true;

    fn decode_document(body: &[u8]) -> Result<Vec<String>, BadReply> {
        natives(body)?.iter().map(encode_bundle_row).collect()
    }

    fn keys(&self) -> Keys {
        let exact = self
            .code
            .as_deref()
            .filter(|code| digits(code))
            .map(|code| (KeyKind::Id, code.into()))
            .into_iter()
            .collect();
        Keys {
            exact,
            words: Vec::new(),
        }
    }

    fn data_date(&self) -> Option<&str> {
        Some(&self.date)
    }
}

fn digits(value: &str) -> bool {
    !value.is_empty() && value.bytes().all(|byte| byte.is_ascii_digit())
}

impl Native {
    /// The disease this disorder states; the public conversion and the card share it.
    fn disease(&self, id: Curie, cx: &mut Problems) -> Disease {
        Disease {
            disorder_type: cx.text("DisorderType", self.disorder_type.as_deref()),
            concept: DiseaseConcept {
                id: Some(id),
                label: cx.text("Name", self.name.as_deref()),
            },
            definition: None,
            obsolete: None,
            consider: None,
            replaced_by: None,
            attribution: self.attribution(cx),
        }
    }
    fn attribution(&self, cx: &mut Problems) -> Attribution {
        Attribution {
            source: biomcp_types::Source::Orphadata.text(),
            record: cx.record.clone(),
            release: cx.text("JDBOR.date", Some(&self.date)),
            version: cx.text("JDBOR.version", self.version.as_deref()),
            url: cx.text("url", Some(&format!("{}{PATH}", super::BASE))),
            approved: None,
            published: None,
            evaluated: None,
            submitter: None,
        }
    }
}

fetch! {
use crate::mapped::Mapped;
use biodata::{DiseaseEndpoint, DiseaseRelation};
use biomcp_fetch::{
    Bundle, DocumentMedia, Fetch, Find, Freshness, KeyKind, Keys, Leg, RequestError, Row,
    RowFormat, encode_bundle_row,
};
use biomcp_types::{DiseaseCard, DiseaseSection};

pub(super) const NAME: &str = "orphadata-xrefs";
const FILE: Bundle<Native> = Bundle {
    spec: &super::SPEC,
    name: NAME,
    path: PATH,
    fresh: Freshness::Days(30),
    row: std::marker::PhantomData,
    format: RowFormat::Document {
        media: DocumentMedia::Xml,
    },
};

pub(crate) const SCHEDULED: &[&dyn biomcp_fetch::ScheduledBundle] = &[&FILE];

pub(super) fn sync(fetch: &Fetch) -> Result<Mapped<biomcp_types::SyncResult>, RequestError> {
    fetch
        .sync(&FILE)
        .map(|info| crate::mapped::bundle_sync(FILE.spec.source, info))
}

pub(super) fn state(leg: &Leg<'_>) -> Result<biomcp_types::LocalBundleState, RequestError> {
    leg.stored_bundle_state(&FILE)
}

fn disorder_rows(
    leg: &Leg<'_>,
    id: &Curie,
) -> Result<(Curie, Vec<Native>, biomcp_fetch::BundleInfo), RequestError> {
    let code = super::orpha_code(id.as_str()).ok_or(biomcp_fetch::InputError::Path)?;
    let canonical = format!("ORPHA:{code}")
        .parse()
        .map_err(|_| biomcp_fetch::InputError::Serialization)?;
    let (rows, info) = leg.stored_rows(&FILE, Find::Exact(KeyKind::Id, code))?;
    Ok((canonical, rows, info))
}

/// Read the disorder identity and classification from the product 1 catalog.
pub fn card(leg: &Leg<'_>, id: &Curie) -> Result<Mapped<Option<DiseaseCard>>, RequestError> {
    let (returned_id, rows, info) = disorder_rows(leg, id)?;
    let mut cx = Problems {
        source: FILE.spec.source,
        record: crate::mapped::record(&returned_id),
        list: crate::mapped::bundle_problems(FILE.spec.source, &info),
    };
    let value = rows.first().map(|row| DiseaseCard {
        requested_id: id.clone(),
        returned_id: returned_id.clone(),
        alias: None,
        disease: row.disease(returned_id.clone(), &mut cx),
        sections: Box::new([DiseaseSection::Prevalence]),
        components: Box::default(),
    });
    Ok(Mapped {
        value,
        problems: cx.list,
        refusals: crate::bundle_mapping::bundle_refusals(&info),
    })
}

/// Read OMIM mappings for the requested ORPHA code, keeping the publisher's direction.
pub fn omim_xrefs(leg: &Leg<'_>, id: &Curie) -> Result<Mapped<Vec<DiseaseRelation>>, RequestError> {
    let (subject_id, rows, info) = disorder_rows(leg, id)?;
    let mut mapped = Mapped {
        value: Vec::new(),
        problems: crate::mapped::bundle_problems(FILE.spec.source, &info),
        refusals: crate::bundle_mapping::bundle_refusals(&info),
    };
    for row in rows {
        let mut cx = Problems {
            source: FILE.spec.source,
            record: crate::mapped::record(&subject_id),
            list: Vec::new(),
        };
        let subject = DiseaseEndpoint {
            id: subject_id.clone(),
            label: cx.text("Name", row.name.as_deref()),
        };
        let attribution = row.attribution(&mut cx);
        for mapping in row.omim {
            if let Some(relation) = relation(mapping, &subject, &attribution, &mut cx) {
                mapped.value.push(relation);
            } else {
                mapped.refusals = crate::Refusal::Refused;
            }
        }
        mapped.problems.extend(cx.list);
    }
    Ok(mapped)
}

fn relation(
    mapping: Omim,
    subject: &DiseaseEndpoint,
    attribution: &Attribution,
    cx: &mut Problems,
) -> Option<DiseaseRelation> {
    let field = "ExternalReference.Reference";
    let number = cx.required(field, mapping.id.as_deref().filter(|value| digits(value)))?;
    let id = cx.optional(field, Some(format!("OMIM:{number}").parse()))?;
    let code = mapping
        .relation
        .as_deref()
        .and_then(|text| text.split_whitespace().next())
        .unwrap_or("ExternalReference");
    let predicate = cx.optional(
        "DisorderMappingRelation",
        Some(format!("orphadata:{code}").parse()),
    )?;
    Some(DiseaseRelation {
        subject: subject.clone(),
        predicate,
        object: DiseaseEndpoint { id, label: None },
        attribution: attribution.clone(),
        description: mapping.relation.map(Into::into),
    })
}
}
