//! NCI's names of up to 20 asked drugs, and which of them it states as one drug's salts and esters.
//! NCI's name search takes one name a request and its grouped kind reads no brands or codes, so the
//! names go in one SPARQL query.
use super::{
    drug::{SHOWN, spelled},
    joined_name,
    keyed::{UNMARKED, literals},
    raw::{Concept, DRUG},
};
use biomcp_fetch::{Leg, RequestError};
use biomcp_types::{DrugNameMatch, NcitDrug, SameDrug, biologic_suffix_base};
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

impl DrugName {
    /// A name of the drug that is no code.
    pub fn form(name: &str) -> Self {
        Self {
            name: name.into(),
            code: false,
            radiation_only: false,
        }
    }
}

/// The drugs that NCI gives the asked names, each with its acid or base and that one's salts and
/// esters.
#[derive(Debug, Default)]
pub struct Families(Vec<Concept>);

/// Read the asked drugs' families in one request.
pub fn families(leg: &Leg<'_>, names: &BTreeSet<String>) -> Result<Families, RequestError> {
    let query = format!(
        "SELECT DISTINCT ?code WHERE {{ ?b :P106 \"{DRUG}\" ; {UNMARKED} VALUES ?k {{ {} }} \
         ?b :A6? ?f . ?c :A6? ?f ; :NHC0 ?code }}",
        literals(names)
    );
    let mut concepts = super::keyed::asked(leg, &query, "synonyms,associations")?.0;
    concepts.sort_by_cached_key(|concept| (concept.name.len(), concept.name.clone()));
    Ok(Families(concepts))
}

impl Families {
    /// The names of the drugs read.
    pub fn drugs(&self) -> impl Iterator<Item = &str> {
        self.0.iter().map(|concept| concept.name.as_ref())
    }

    /// Whether NCI states one name as a salt or ester of the other. Two salts of one drug are not.
    pub fn states(&self, left: &str, right: &str) -> bool {
        let given = |name| self.0.iter().filter(move |concept| concept.gives(name));
        given(left).any(|left| {
            given(right).any(|right| {
                left.code == right.code
                    || base_of(left) == right.code.as_str()
                    || base_of(right) == left.code.as_str()
            })
        })
    }

    /// The other salts and esters of the drug that this name is a form of, each with the names that
    /// neither this form nor the drug has.
    pub fn siblings(&self, name: &str) -> Vec<(&str, Vec<&str>)> {
        let given = self.0.iter().filter(|concept| concept.gives(name));
        let bases: BTreeSet<_> = given.filter_map(|concept| concept.free_form()).collect();
        let (kept, others): (Vec<_>, Vec<_>) = self
            .0
            .iter()
            .filter(|concept| {
                bases.contains(&concept.code)
                    || concept.free_form().is_some_and(|of| bases.contains(of))
            })
            .partition(|concept| concept.gives(name) || bases.contains(&concept.code));
        let own = |own: &&str| !kept.iter().any(|kept| kept.gives(own));
        let siblings = others.into_iter().map(|concept| {
            let names = concept.own_names().map(|name| name.name.as_ref());
            (concept.name.as_ref(), names.filter(own).collect())
        });
        siblings.collect()
    }

    /// NCI's names of an asked drug and its salts: preferred names, codes, brands, then synonyms.
    /// `None` where NCI has no single drug for it. A drug is asked by one or more names, and the
    /// first one that NCI has decides. `same` says whether a salt or ester is the same drug; the
    /// names of those that aren't come second.
    pub fn names(
        &self,
        asked: &[Box<str>],
        same: SameDrug<'_>,
    ) -> Option<(Vec<DrugName>, Vec<Box<str>>)> {
        let Some((name, base)) = asked.iter().find_map(|name| Some((name, self.base(name)?)))
        else {
            return radiation_name(asked, &self.0).map(|names| (names, Vec::new()));
        };
        let family = || self.0.iter().filter(|concept| base_of(concept) == base);
        let given = |concept: &&Concept| concept.gives(name);
        let free = family().find(|concept| concept.code.as_str() == base);
        let free = free.filter(|free| {
            given(free)
                || family()
                    .filter(given)
                    .any(|own| same(&own.name, &free.name))
        });
        // Another salt of the asked one's drug is another form, not the asked drug.
        let asked_base = free.is_some_and(|free| given(&free));
        let (own, apart): (Vec<_>, Vec<_>) = family().partition(|concept| {
            let base = free.is_some_and(|free| free.code == concept.code);
            given(concept)
                || base
                || asked_base && free.is_some_and(|free| same(&concept.name, &free.name))
        });
        let kind = |kind: &'static str| {
            let own = own.iter().flat_map(move |concept| concept.own_names());
            let typed = own.filter(move |name| name.term_type.as_deref() == Some(kind));
            typed
                .map(|name| name.name.as_ref())
                .filter(|name| usable(name))
        };
        let names = spelled(SHOWN.into_iter().chain(["SY"]).flat_map(kind));
        let codes: BTreeSet<_> = kind("CN").map(joined_name).collect();
        let named = |name: &str| DrugName {
            code: codes.contains(&joined_name(name)),
            ..DrugName::form(name)
        };
        Some((
            names.into_iter().map(named).collect(),
            apart
                .into_iter()
                .map(|concept| concept.name.clone())
                .collect(),
        ))
    }

    /// The acid or base of the one drug that NCI or FDA calls by this name.
    fn base(&self, name: &str) -> Option<&str> {
        // NCI lists a biosimilar such as trastuzumab-dkst as a synonym of its reference drug.
        let biosimilar = biologic_suffix_base(name).is_some();
        let given = self.0.iter().filter(|concept| concept.gives(name));
        let mut bases: BTreeSet<_> = given
            .filter(|concept| !biosimilar || DrugNameMatch::same_identity(&concept.name, name))
            .map(base_of)
            .collect();
        // A code such as TG01 that two drugs share names neither.
        bases.pop_first().filter(|_| bases.is_empty())
    }
}

/// The concept of a drug's acid or base: the one NCI states, else the drug's own.
fn base_of(concept: &Concept) -> &str {
    concept.free_form().unwrap_or(&concept.code).as_str()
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
