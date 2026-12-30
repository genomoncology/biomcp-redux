//! Which classes hold drugs against a target, by the names of the class and of the target.
use super::{joined_name, raw::Concept};
use std::collections::BTreeSet;

/// Words a class name may hold between the target and the kind of drug.
const BETWEEN: [&str; 9] = [
    "mutant",
    "mutated",
    "selective",
    "targeting",
    "targeted",
    "tyrosine",
    "kinase",
    "exon",
    "positive",
];
/// Words that say what kind of drug a class holds.
const KINDS: [&str; 15] = [
    "inhibitor",
    "degrader",
    "agent",
    "antagonist",
    "agonist",
    "modulator",
    "activator",
    "stabilizer",
    "antibody",
    "monoclonal",
    "bispecific",
    "drug",
    "conjugate",
    "vaccine",
    "immunoconjugate",
];

/// Every name of one target, however it is joined: "HER-2" and "HER2" are one.
#[derive(Default)]
pub(super) struct Names(BTreeSet<String>);

impl Names {
    pub(super) fn add<'a>(&mut self, names: impl IntoIterator<Item = &'a str>) {
        self.0.extend(names.into_iter().map(joined_name));
    }
    pub(super) fn add_own(&mut self, concept: &Concept) {
        self.add(concept.own_names().map(|name| name.name.as_ref()));
    }

    /// Whether this names a class of drugs against the target, such as "KRAS G12C Inhibitor",
    /// "Pan-KRAS Inhibitor" or "Anti-c-Met Monoclonal Antibody". "ALK/c-Met Inhibitor" is a class
    /// against two targets, and "Anti-B7-H4 Antibody" is against B7-H4, not B7.
    pub(super) fn has_class(&self, class: &str) -> bool {
        if class.contains('/') {
            return false;
        }
        let words = words(class);
        let before = words
            .iter()
            .take_while(|word| ["pan", "anti", "c", "mutant"].contains(&word.as_str()))
            .count();
        (0..=before).any(|start| {
            let mut name = String::new();
            words.iter().enumerate().skip(start).any(|(at, word)| {
                name.push_str(&joined_name(word));
                self.0.contains(&name) && words.get(at + 1..).is_some_and(only_kinds)
            })
        })
    }
}

/// Whether the rest of a class name says only which drugs it holds.
fn only_kinds(rest: &[String]) -> bool {
    let mut exon = false;
    let kinds: Vec<_> = rest
        .iter()
        .skip_while(|word| {
            let number = exon && word.chars().all(|c| c.is_ascii_digit());
            exon = *word == "exon";
            number || BETWEEN.contains(&word.as_str()) || change(word)
        })
        .collect();
    !kinds.is_empty() && kinds.iter().all(|word| KINDS.contains(&word.as_str()))
}

/// A change of one amino acid, such as "g12c" or "t790m".
fn change(word: &str) -> bool {
    let at = word
        .trim_start_matches(|c: char| c.is_ascii_lowercase())
        .trim_end_matches(|c: char| c.is_ascii_lowercase());
    word.starts_with(|c: char| c.is_ascii_lowercase())
        && word.ends_with(|c: char| c.is_ascii_lowercase())
        && at.len() > 1
        && at.chars().all(|c| c.is_ascii_digit())
}

fn words(text: &str) -> Vec<String> {
    text.split([' ', '-'])
        .filter(|word| !word.is_empty())
        .map(str::to_lowercase)
        .collect()
}

/// A target concept's name without its reference sequence: "KRAS NP_004976.2:p.G12C" is
/// "KRAS G12C".
pub(super) fn short_name(name: &str) -> Box<str> {
    match name.split_once(" NP_") {
        Some((gene, change)) => change.split_once(":p.").map_or_else(
            || name.into(),
            |(_, change)| format!("{gene} {change}").into(),
        ),
        None => name.into(),
    }
}
