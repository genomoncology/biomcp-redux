//! What one registered intervention gives, read once a trial.
use super::super::drugs::DRUG_TYPES;
use super::names::{candidate_keys, is_non_drug_piece, is_placebo, single_keys, strip_affixes};
use super::split::split_combo;
use crate::ncit::joined_name;
use std::collections::BTreeSet;

pub(super) struct InterventionInput<'a> {
    pub(super) kind: Option<&'a str>,
    pub(super) name: Option<&'a str>,
    pub(super) other_names: &'a [Box<str>],
    pub(super) arm_labels: &'a [Box<str>],
    /// Radiation aliases can name a drug given alongside the radiation.
    pub(super) radiation_aliases: BTreeSet<String>,
    /// Spellings that can match without checking the radiation aliases.
    pub(super) keys: BTreeSet<String>,
    /// What the name gives, part by part, whatever the type.
    pub(super) comps: Vec<ActiveComp>,
    /// Letters and digits of the name; empty for placebo.
    pub(super) joined: String,
}

impl<'a> InterventionInput<'a> {
    pub(super) fn new(
        kind: Option<&'a str>,
        name: Option<&'a str>,
        other_names: &'a [Box<str>],
        arm_labels: &'a [Box<str>],
    ) -> Self {
        let active = name.filter(|name| !is_placebo(name));
        let mut keys: BTreeSet<_> = active.into_iter().flat_map(candidate_keys).collect();
        let mut radiation_aliases = BTreeSet::new();
        let radiation = kind == Some("RADIATION");
        let aliases = if radiation {
            &mut radiation_aliases
        } else {
            &mut keys
        };
        for other in other_names {
            if active.is_some() && !is_placebo(other) {
                aliases.extend(candidate_keys(other));
            }
        }
        let other_names = if radiation { &[] } else { other_names };
        Self {
            kind,
            name,
            other_names,
            arm_labels,
            keys,
            radiation_aliases,
            comps: active
                .filter(|_| can_match_drug(kind))
                .map(|name| active_components(name.trim(), other_names))
                .unwrap_or_default(),
            joined: active.map(joined_name).unwrap_or_default(),
        }
    }

    /// Whether the registry files it as a drug; only such ones are listed in `added_with`.
    pub(super) fn is_filed_as_drug(&self) -> bool {
        self.kind.is_some_and(|kind| DRUG_TYPES.contains(&kind))
    }
}

/// One drug that an intervention gives.
pub(super) struct ActiveComp {
    pub(super) display: Box<str>,
    pub(super) key: String,
    pub(super) keys: BTreeSet<String>,
}

/// Intervention types that can carry a drug. `OTHER` holds drugs and questionnaires alike, and
/// `RADIATION` radioactive drugs and external beams.
pub(super) fn can_match_drug(kind: Option<&str>) -> bool {
    kind.is_some_and(|k| DRUG_TYPES.contains(&k) || matches!(k, "OTHER" | "RADIATION"))
}

fn active_components(name: &str, other_names: &[Box<str>]) -> Vec<ActiveComp> {
    let pieces: Vec<String> = split_combo(name)
        .into_iter()
        .filter(|p| !is_placebo(p) && !is_non_drug_piece(p))
        .collect();
    let others: Vec<_> = other_names
        .iter()
        .filter(|other| !is_placebo(other))
        .map(|other| split_combo(other))
        .collect();
    let unsplit = pieces.len() == 1;
    let count = pieces.len();
    let comp = |(at, piece): (usize, String)| {
        let mut keys = single_keys(&piece);
        for parts in &others {
            // Another name of a combination counts part by part, if it has as many.
            let same = parts
                .iter()
                .enumerate()
                .filter(|(part, _)| unsplit || (parts.len() == count && *part == at));
            keys.extend(same.flat_map(|(_, part)| single_keys(part)));
        }
        ActiveComp {
            key: joined_name(&strip_affixes(&piece)),
            display: piece.into(),
            keys,
        }
    };
    pieces.into_iter().enumerate().map(comp).collect()
}
