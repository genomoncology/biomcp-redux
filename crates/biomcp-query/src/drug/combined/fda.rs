//! Keep FDA's spelling for the exact request and its component names for matching.
use super::{Combination, resolve, split};
use biomcp_adapters::openfda_ingredients as fda;
use biomcp_fetch::{Leg, RequestError};
use biomcp_types::{Source, alphanumeric_words};
use std::collections::BTreeSet;

struct Cell<'a> {
    term: &'a str,
    names: Vec<String>,
}

fn words(text: &str) -> Vec<&str> {
    let mut words = alphanumeric_words(text).collect::<Vec<_>>();
    words.sort_unstable();
    words
}

fn contains_name(part: &str, name: &str) -> bool {
    let sorted = words(name);
    alphanumeric_words(part)
        .collect::<Vec<_>>()
        .windows(sorted.len().max(1))
        .any(|span| words(&span.join(" ")) == sorted)
}

fn matches(name: &str, part: &str) -> bool {
    fda::begins(name, part) || words(name) == words(part)
}

impl Cell<'_> {
    fn holds(&self, part: &str) -> bool {
        self.names.iter().any(|name| matches(name, part))
    }

    fn contains_all(&self, c: &Combination) -> bool {
        self.names.len() > 1 && c.parts.iter().all(|part| self.holds(part))
    }

    fn describe(&self, c: &mut Combination) {
        for name in &self.names {
            match c.parts.iter().find(|part| matches(name, part)) {
                None => {
                    c.extra.insert(self.term.to_lowercase());
                }
                Some(part) if name != part && fda::begins(name, part) => {
                    c.forms.insert(name.clone());
                }
                _ => (),
            }
        }
    }
}

impl Combination {
    pub(super) fn selector(
        &self,
        leg: &Leg<'_>,
        fallback: &mut bool,
    ) -> Result<Option<(Self, String)>, RequestError> {
        let query = self.words();
        let terms = fda::names(leg, &query)?;
        let cells = self.ingredients(&terms);
        if let [part] = self.parts.as_slice()
            && cells
                .iter()
                .any(|cell| cell.names.iter().any(|name| words(name) == words(part)))
        {
            return Ok(None);
        }
        let combined = self.confirmed(|part| cells.iter().any(|cell| cell.holds(part)));
        let substances = combined.as_ref().map(|c| c.substances(leg, &cells));
        let generic = if leg.spec().source == Source::OpenfdaLabel {
            fda::generic_names(leg, &query, substances.as_deref())?
        } else {
            Vec::new()
        };
        let kits = generic
            .iter()
            .map(|term| Cell {
                term,
                names: split(term),
            })
            .collect::<Vec<_>>();
        if cells.is_empty() && kits.is_empty() && !*fallback {
            // A joint miss alone says nothing about the parts on their own.
            let separate = fda::separate_names(leg, &query)?;
            let names = self.ingredients(&separate);
            *fallback = self
                .confirmed(|part| names.iter().any(|c| c.holds(part)))
                .is_some();
            return Ok(None);
        }
        let Some(mut combined) = combined.or_else(|| {
            kits.iter()
                .find_map(|kit| self.confirmed(|part| kit.holds(part)))
        }) else {
            return Ok(None);
        };
        let kits = kits
            .iter()
            .filter(|kit| kit.contains_all(&combined))
            .collect::<Vec<_>>();
        let names = kits.iter().map(|kit| kit.term).collect::<Vec<_>>();
        let Some(selector) = fda::selector(substances, &names) else {
            return Ok(None);
        };
        for cell in cells.iter().chain(kits) {
            cell.describe(&mut combined);
        }
        Ok(Some((combined, selector)))
    }

    fn substances(&self, leg: &Leg<'_>, cells: &[Cell<'_>]) -> String {
        let groups = self
            .parts
            .iter()
            .map(|part| {
                cells
                    .iter()
                    .filter(|cell| cell.holds(part))
                    .map(|cell| cell.term)
                    .collect()
            })
            .collect::<Vec<_>>();
        fda::ingredients(leg, &groups)
    }

    fn ingredients<'a>(&self, terms: &'a [String]) -> Vec<Cell<'a>> {
        let records = terms
            .iter()
            .map(|s| s.to_lowercase())
            .collect::<BTreeSet<_>>();
        terms
            .iter()
            .map(|term| {
                let names = split(term);
                // A comma can invert one name (ESTROGENS, CONJUGATED) or join
                // a co-pack. Separate entries in the same count attest a list.
                let lower = term.to_lowercase();
                let inverted = term.contains(',')
                    && !names.iter().any(|n| records.contains(n))
                    && self.parts.iter().any(|part| contains_name(part, &lower));
                let names = if inverted {
                    vec![lower]
                } else {
                    names
                        .into_iter()
                        .flat_map(|name| {
                            // Some cells concatenate a whole list without punctuation.
                            let parts = name.split_whitespace().collect::<Vec<_>>();
                            resolve::run_of_names(&parts, &|part| {
                                part != name && records.contains(part)
                            })
                            .unwrap_or_else(|| vec![name])
                        })
                        .collect()
                };
                Cell { term, names }
            })
            .collect()
    }
}
