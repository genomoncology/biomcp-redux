//! NCI's names of up to 20 asked drugs. NCI's name search takes one name a request and its grouped
//! kind reads no brands or codes, so the names go in one SPARQL query, and the salts in a second.
use super::{
    drug::{SHOWN, spelled},
    joined_name,
    keyed::{UNMARKED, keyed},
    raw::{Concept, DRUG},
};
use biomcp_fetch::{Leg, RequestError};
use biomcp_types::{DrugNameMatch, NcitDrug, biologic_suffix_base};
use std::collections::BTreeSet;

/// One of NCI's names of a drug.
#[derive(Debug, Clone)]
pub struct DrugName {
    /// The name as NCI writes it.
    pub name: Box<str>,
    /// Whether NCI types it as a code name, in any spelling: two companies can give the same code.
    pub code: bool,
    /// Compare only with a radiation intervention's own name. Never a search term.
    pub(crate) radiation_only: bool,
}

/// NCI's names of each asked drug and its salts: preferred names, codes, brands, then synonyms.
/// `None` where NCI has no single concept for it. A drug is asked by one or more names, and the
/// first one that NCI has decides.
pub fn drug_names_batch(
    leg: &Leg<'_>,
    asked: &[Vec<Box<str>>],
) -> Result<Vec<Option<Vec<DrugName>>>, RequestError> {
    let keys = asked.iter().flatten();
    let keys = keys.map(|name| DrugNameMatch::identity_key(name)).collect();
    let drugs = |key: &str, keys: &BTreeSet<_>| keyed(leg, (DRUG, "synonyms"), key, keys);
    let mut concepts = drugs(UNMARKED, &keys)?;
    let bases: Vec<_> = asked.iter().map(|names| base(names, &concepts)).collect();
    let found: BTreeSet<_> = bases.iter().flatten().cloned().collect();
    if !found.is_empty() {
        let salts = DrugNameMatch::SALT_OR_ESTER_WORDS.join("|");
        let unsalted = format!(
            ":P108 ?n . BIND(LCASE(REPLACE(STR(?n), \"( ({salts}))+$\", \"\", \"i\")) AS ?k)"
        );
        concepts.extend(drugs(&unsalted, &found)?);
    }
    concepts.sort_by_cached_key(|concept| (concept.name.len(), concept.name.clone()));
    let names = |base: String| {
        let of_drug = || {
            concepts
                .iter()
                .filter(|concept| concept_base(concept) == base)
        };
        let kind = |kind| {
            let mut names = Vec::new();
            for concept in of_drug() {
                names.extend(concept.named(&[kind]));
            }
            names.into_iter().filter(|name| usable(name))
        };
        let names = spelled(SHOWN.into_iter().chain(["SY"]).flat_map(kind));
        let codes: BTreeSet<_> = kind("CN").map(joined_name).collect();
        let named = |name: &str| DrugName {
            name: name.into(),
            code: codes.contains(&joined_name(name)),
            radiation_only: false,
        };
        names.into_iter().map(named).collect()
    };
    Ok(bases
        .into_iter()
        .zip(asked)
        .map(|(base, asked)| base.map(names).or_else(|| radiation_name(asked, &concepts)))
        .collect())
}

/// Does NCI place the asked drug anywhere under Radiopharmaceutical Compound?
/// Ask only for a match through a radiation alias. P90 includes brands and codes.
pub(crate) fn radiopharmaceutical(leg: &Leg<'_>, names: &[Box<str>]) -> Result<bool, RequestError> {
    let terms = names
        .iter()
        .map(|name| serde_json::Value::from(name.to_lowercase()).to_string())
        .collect::<Vec<_>>()
        .join(", ");
    let query = format!(
        "SELECT DISTINCT ?code WHERE {{ ?c rdfs:subClassOf* :C1446 ; :NHC0 ?code ; :P90 ?s . \
         FILTER(LCASE(STR(?s)) IN ({terms})) }}"
    );
    let (found, _) = super::keyed::asked(leg, &query, "minimal")?;
    Ok(!found.is_empty())
}

/// A glossary term can identify the registry's radiation name even when it isn't
/// a search synonym. Require one concept, without expanding its salts or aliases.
fn radiation_name(asked: &[Box<str>], concepts: &[Concept]) -> Option<Vec<DrugName>> {
    let mut matches = concepts
        .iter()
        .filter(|concept| asked.iter().any(|name| concept.glossary_term(name)));
    let first = matches.next()?;
    matches.all(|other| other.code == first.code).then(|| {
        vec![DrugName {
            name: first.name.clone(),
            code: false,
            radiation_only: true,
        }]
    })
}

/// The preferred name, without its salt, of the one drug that NCI or FDA calls by one of `names`.
fn base(names: &[Box<str>], concepts: &[Concept]) -> Option<String> {
    names.iter().find_map(|name| {
        // NCI lists a biosimilar such as trastuzumab-dkst as a synonym of its reference drug.
        let biosimilar = biologic_suffix_base(name).is_some();
        let mut bases: BTreeSet<_> = concepts
            .iter()
            .filter(|concept| concept.gives(name))
            .filter(|concept| !biosimilar || DrugNameMatch::same_identity(&concept.name, name))
            .map(concept_base)
            .collect();
        // A code such as TG01 that two drugs share names neither.
        bases.pop_first().filter(|_| bases.is_empty())
    })
}

fn concept_base(concept: &Concept) -> String {
    let name = concept.name.as_ref();
    DrugNameMatch::salt_base(name)
        .unwrap_or(name)
        .to_lowercase()
}

/// NCI's first name of a listed drug that a trial may call it by, and that the registry can search.
/// A drug with a description alone, such as "Autologous mDC3/8-KRAS Vaccine", has none.
pub fn trial_name(drug: &NcitDrug) -> Option<&str> {
    std::iter::once(&drug.name)
        .chain(&drug.other_names)
        .map(AsRef::as_ref)
        .find(|name| usable(name) && crate::ctgov::name_fits(name))
}

/// Whether a name is one that a trial would call the drug by. A description such as "KRAS G12D
/// Inhibitor RG6620" or "KRAS Peptide Vaccine" also names other drugs or none.
fn usable(name: &str) -> bool {
    const DESCRIPTIONS: [&str; 11] = [
        "inhibitor",
        "agonist",
        "antagonist",
        "degrader",
        "targeting",
        "vaccine",
        "antibody",
        "conjugate",
        "regimen",
        "therapy",
        "cells",
    ];
    let lower = name.to_lowercase();
    joined_name(name).len() >= 3
        && !name.contains(['(', ')', '[', ']', ';', '#', '*'])
        && !DESCRIPTIONS.iter().any(|word| lower.contains(word))
}
