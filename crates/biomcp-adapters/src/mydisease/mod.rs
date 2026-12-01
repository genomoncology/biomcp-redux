//! Canonical mydisease publisher declaration.
use biomcp_fetch::Input;
mod map;
mod native;
mod raw;
use biodata::Curie;
use biomcp_fetch::{Arg, BadReply, Freshness, InputError, Leg, PathSegment, RequestError};
use biomcp_fetch::{KeyUse, SourceSpec, Terms};
use biomcp_types::{Source, Use};
pub use native::{Component, Record, Reference, Value};
/// Complete exact annotation before independently bounded response pages.
#[derive(Debug)]
pub struct Annotation {
    /// Exact identity with optional native alias proof.
    pub card: biomcp_types::DiseaseCard,
    /// One row per distinct synonym text, listing every other component row that states it.
    pub synonyms: Vec<biomcp_types::DiseaseSynonymItem>,
    /// Every native cross-reference with its original source field predicate.
    pub xrefs: Vec<biodata::DiseaseRelation>,
    /// Direct component parents, without ancestors or alternatives.
    pub parents: Vec<biodata::DiseaseRelation>,
}
/// Read and map one exact annotation without additional source requests.
pub fn annotation(leg: &Leg<'_>, id: &Curie) -> Result<crate::Mapped<Annotation>, RequestError> {
    map::annotation(get(leg, id)?)
}
/// Read direct parents' own labels in one batch; ancestors are never read.
/// Keys are the parent identifiers; a parent without a self-stated label is left out.
pub fn parent_labels(
    leg: &Leg<'_>,
    ids: &[Curie],
) -> Result<crate::Mapped<std::collections::HashMap<String, biodata::Text>>, RequestError> {
    let mut keys: Vec<Box<str>> = Vec::new();
    for id in ids {
        let key: Box<str> = id.to_string().into();
        if supported_id(&key) && !keys.contains(&key) {
            keys.push(key);
        }
    }
    if keys.is_empty() {
        return Ok(map::labels(raw::LabelHits(Vec::new()), &[]));
    }
    let fields = crate::disease_sources::components::allowed_fields(leg, LABEL_FIELDS)?;
    let hits = leg
        .call(
            &LABELS,
            Input::Params(&[("ids", Arg::Ids(&keys)), ("fields", Arg::Text(&fields))]),
            biomcp_fetch::Read::<raw::LabelHits>::json(),
        )?
        .value;
    Ok(map::labels(hits, ids))
}
use std::time::Duration;
/// Publisher policy shared by health, admission and response outcomes.
pub static SPEC: SourceSpec = SourceSpec {
    destinations: biomcp_fetch::Destinations::Primary,
    user_agent: None,
    source: Source::MyDisease,
    base: "https://mydisease.info/v1",
    terms: Terms {
        name: "MyDisease source-specific terms",
        url: "https://docs.mydisease.info/en/latest/doc/data.html",
        usage: Use::Attribution,
    },
    quota: &crate::quotas::BIOTHINGS,
    key: KeyUse::None,
    deadline: Duration::from_secs(15),
    command_budget: None,
};
const GET: biomcp_fetch::Endpoint = SPEC.get("/disease").fresh(Freshness::Days(7));
const FIELDS: &str = "mondo,disease_ontology";
const LABELS: biomcp_fetch::Endpoint = SPEC
    .post_form("/disease")
    .idempotent()
    .fresh(Freshness::Days(7));
const LABEL_FIELDS: &str = "mondo.mondo,mondo.label,disease_ontology.doid,disease_ontology.name";

pub(crate) const ABSENCE_SCOPE: &str = "MyDisease.info found no matching record. Cross-reference lookups require a matching MONDO record.";
/// Whether an identifier is a MONDO concept or one that MyDisease resolves through a MONDO cross-reference.
pub fn supported_id(id: &str) -> bool {
    id.split_once(':').is_some_and(|(namespace, local)| {
        namespace == "MONDO" && !local.is_empty() && local.bytes().all(|v| v.is_ascii_digit())
    }) || xref(id).is_some()
}

/// The MONDO cross-reference field that names this identifier, with the identifier in that field's spelling.
/// MyDisease reads DOID, OMIM and Orphanet identifiers as the MONDO record that states them.
pub(super) fn xref(id: &str) -> Option<(&'static str, String)> {
    let (namespace, local) = id.split_once(':')?;
    if local.is_empty() || !local.bytes().all(|v| v.is_ascii_digit()) {
        return None;
    }
    match namespace {
        "DOID" => Some(("doid", id.to_owned())),
        _ if namespace.eq_ignore_ascii_case("OMIM") => Some(("omim", format!("OMIM:{local}"))),
        _ if ["ORPHA", "Orphanet"]
            .iter()
            .any(|prefix| prefix.eq_ignore_ascii_case(namespace)) =>
        {
            Some(("orphanet", format!("ORPHANET:{local}")))
        }
        _ => None,
    }
}

/// Read one exact MONDO annotation, or the MONDO annotation that cross-references a DOID, OMIM or Orphanet
/// identifier, with no search, fallback or fanout.
pub fn get(leg: &Leg<'_>, id: &Curie) -> Result<Record, RequestError> {
    if !supported_id(id.as_str()) {
        return Err(InputError::Path.into());
    }
    let identifier = xref(id.as_str()).map_or_else(|| id.to_string(), |(_, spelling)| spelling);
    let fields = crate::disease_sources::components::allowed_fields(leg, FIELDS)?;
    let endpoint = GET.clone().with_segments(&[PathSegment::new(&identifier)?]);
    let (raw, metadata) = leg
        .call(
            &endpoint,
            Input::Params(&[("fields", Arg::Text(&fields))]),
            biomcp_fetch::Read::<raw::Document>::json().check(&|record| {
                if record.matches(id, &fields) {
                    Ok(())
                } else {
                    Err(BadReply)
                }
            }),
        )
        .map(|received| (received.value, received.meta))?;
    // Ignore any unrequested component even when an old replay contains it.
    let mut components = Vec::new();
    let mut problems = crate::mapped::Problems {
        source: Source::MyDisease,
        record: crate::mapped::record(&raw.id),
        list: Vec::new(),
    };
    for (field, name, value, prefix) in [
        ("mondo", "mondo", raw.mondo, "MONDO:"),
        ("disease_ontology", "doid", raw.disease_ontology, "DOID:"),
    ] {
        if !fields.split(',').any(|f| f == field) {
            continue;
        }
        if let Some(value) = problems.field(field, value) {
            if value.id.to_string().starts_with(prefix) {
                components.push(native::component(name, value));
            } else {
                problems.required::<()>(&format!("{field}.id"), None);
            }
        }
    }
    let version = problems.field("_version", raw.version);
    Ok(Record {
        problems: problems.list,
        requested_id: id.clone(),
        returned_id: raw.id,
        version,
        components: components.into(),
        metadata,
    })
}

/// Complete source policy and command declaration.
pub(crate) mod decl;
