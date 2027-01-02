//! Which interventions, arms and titles name one asked drug.
use super::interventions::{InterventionInput, can_match_drug};
use super::names::{asked_keys, is_product_form};
use super::split::{WordTerm, word_tokens, written_parts};
use crate::ncit::joined_name;
use biomcp_types::biologic_suffix_base;
use std::collections::BTreeSet;

/// The names of one asked drug, prepared for comparing.
pub(super) struct DrugMatcher {
    keys: BTreeSet<String>,
    pub(super) radiopharmaceutical: bool,
    pub(super) radiation_name: Option<String>,
    /// Whole words that name the drug in a title or an arm's label.
    terms: Vec<WordTerm>,
    /// The reference drug of an asked biosimilar such as infliximab-dyyb.
    reference: Option<String>,
    /// Words such as "liposomal" in the drug's own names.
    product_forms: BTreeSet<String>,
    /// What a combination product holds, by its written-out name.
    pub(super) parts: Vec<Box<str>>,
    part_keys: Vec<BTreeSet<String>>,
    part_terms: Vec<WordTerm>,
}

impl DrugMatcher {
    /// `names` starts with the name asked for.
    pub(super) fn new(names: &[&str]) -> Self {
        let reference = names.first().and_then(|name| biologic_suffix_base(name));
        let product_forms: BTreeSet<_> = names
            .iter()
            .flat_map(|name| word_tokens(name))
            .filter(|word| is_product_form(word))
            .collect();
        // "Daunorubicin and cytarabine liposome" is not daunorubicin beside cytarabine.
        let parts = if product_forms.is_empty() {
            let mut written = names.iter().map(|name| written_parts(name));
            written.find(|parts| !parts.is_empty()).unwrap_or_default()
        } else {
            Vec::new()
        };
        Self {
            radiation_name: None,
            radiopharmaceutical: false,
            keys: names
                .iter()
                .flat_map(|name| asked_keys(name, reference.is_none()))
                .collect(),
            terms: names
                .iter()
                .filter_map(|name| WordTerm::compile(name))
                .collect(),
            reference: reference.map(joined_name),
            product_forms,
            part_keys: parts.iter().map(|part| asked_keys(part, true)).collect(),
            part_terms: parts
                .iter()
                .filter_map(|part| WordTerm::compile(part))
                .collect(),
            parts,
        }
    }

    /// Match each part of a combination by its drug's other names too.
    pub(super) fn add_part_names(&mut self, names: &[(Box<str>, Vec<String>)]) {
        for (part, keys) in self.parts.iter().zip(&mut self.part_keys) {
            let named = names.iter().filter(|(named, _)| named == part);
            let others = named.flat_map(|(_, others)| others);
            keys.extend(others.flat_map(|name| asked_keys(name, true)));
        }
    }

    /// The same drug by only these of its names, its product forms being those of all of them.
    pub(super) fn only(&self, names: &[&str]) -> Self {
        Self {
            product_forms: self.product_forms.clone(),
            ..Self::new(names)
        }
    }

    /// Whether a trial names the drug anywhere: in an intervention, a title or an arm's label.
    pub(super) fn names_drug(
        &self,
        texts: &[Vec<String>],
        interventions: &[InterventionInput<'_>],
    ) -> bool {
        interventions
            .iter()
            .any(|intr| self.matches_intervention(intr))
            || self.holds_parts(&interventions.iter().collect::<Vec<_>>())
            || self.named_in(texts)
    }

    /// Whether the drug is listed only among this radiation intervention's other names.
    pub(super) fn radiation_alias(&self, intr: &InterventionInput<'_>) -> bool {
        !self.keys.is_disjoint(&intr.radiation_aliases) && !self.matches_directly(intr)
    }

    /// A whole radiation intervention identified by its NCI name or a radiopharmaceutical alias.
    pub(super) fn matches_radiation_name(&self, intr: &InterventionInput<'_>) -> bool {
        self.glossary_match(intr) || (self.radiopharmaceutical && self.radiation_alias(intr))
    }

    fn glossary_match(&self, intr: &InterventionInput<'_>) -> bool {
        intr.kind == Some("RADIATION") && self.radiation_name.as_ref() == Some(&intr.joined)
    }

    /// Whether one intervention is the drug, or holds every part of a combination.
    pub(super) fn matches_intervention(&self, intr: &InterventionInput<'_>) -> bool {
        self.matches_directly(intr) || !self.keys.is_disjoint(&intr.radiation_aliases)
    }

    pub(super) fn matches_directly(&self, intr: &InterventionInput<'_>) -> bool {
        if self.glossary_match(intr) {
            return true;
        }
        can_match_drug(intr.kind)
            && !self.lists_biosimilars(intr)
            && (self.keys.iter().any(|key| intr.keys.contains(key)) || self.holds_parts(&[intr]))
    }

    /// Whether these interventions together hold every part of a combination.
    pub(super) fn holds_parts(&self, linked: &[&InterventionInput<'_>]) -> bool {
        let held = |part: &BTreeSet<String>| {
            linked
                .iter()
                .any(|intr| can_match_drug(intr.kind) && !part.is_disjoint(&intr.keys))
        };
        !self.part_keys.is_empty() && self.part_keys.iter().all(held)
    }

    /// NCI-sponsored trials give trastuzumab every biosimilar's name at once, which names none.
    fn lists_biosimilars(&self, intr: &InterventionInput<'_>) -> bool {
        let Some(reference) = &self.reference else {
            return false;
        };
        let listed: BTreeSet<_> = intr
            .other_names
            .iter()
            .filter(|other| {
                biologic_suffix_base(other).is_some_and(|base| joined_name(base) == *reference)
            })
            .map(|other| joined_name(other))
            .collect();
        listed.len() > 1
    }

    /// Whether an active component is the drug or a part of it.
    pub(super) fn is_own(&self, component: &BTreeSet<String>) -> bool {
        !self.keys.is_disjoint(component)
            || self
                .part_keys
                .iter()
                .any(|part| !part.is_disjoint(component))
    }

    /// Whether a title or an arm's label names the drug, or every part of it.
    pub(super) fn named_in(&self, texts: &[Vec<String>]) -> bool {
        let stands =
            |term: &WordTerm, text: &[String]| term.matches_tokens(text, &self.product_forms);
        texts.iter().any(|text| {
            self.terms.iter().any(|term| stands(term, text))
                || (!self.part_terms.is_empty()
                    && self.part_terms.iter().all(|term| stands(term, text)))
        })
    }
}
