//! Resolve a whole ingredient against the selected source. DDInter has a local
//! name index. At remote sources only the records already read can attest a match.
use super::{Name, matches_record};
use crate::Ctx;
use biodata::DrugId;
use biomcp_adapters::ddinter;
use biomcp_fetch::Leg;
use biomcp_types::{DrugHeader, DrugNameMatch, DrugSource, SameDrug};

#[derive(Clone, Debug)]
pub(in crate::drug::aliases) struct Record {
    pub id: Option<DrugId>,
    pub name: String,
    pub others: Vec<String>,
}

#[derive(Clone, Debug)]
pub(in crate::drug::aliases) enum Neighbour {
    /// Another substance listed alongside the asked name, confirmed by a distinct ChEMBL record.
    OtherSubstance { record: Record, source: DrugSource },
    /// A name listed by another source whose ChEMBL identity could not be checked.
    Unchecked { record: Record, source: DrugSource },
}

pub(in crate::drug::aliases) enum AliasOutcome {
    Same,
    Neighbour(Neighbour),
    None,
}

impl Record {
    pub(super) fn header(h: &DrugHeader) -> Option<Self> {
        Some(Self {
            id: Some(h.id.clone()),
            others: Vec::new(),
            name: h.name.as_ref()?.to_string(),
        })
    }
    pub(super) fn term(&self) -> String {
        if self.name.contains(',')
            && let Some(id) = &self.id
        {
            return id.to_string();
        }
        self.name.to_lowercase()
    }
}

pub(in crate::drug::aliases) enum Identity {
    Found(Record),
    Choices(Vec<Record>),
    Missing,
    Unknown,
}

/// The record on a page that names the ingredient, alone or among others.
pub(super) fn on_page(
    same: SameDrug<'_>,
    source: DrugSource,
    records: &[Record],
    part: &str,
) -> Option<String> {
    records.iter().find_map(|record| {
        let pieces = record.name.split(['+', '/']);
        let mut pieces = pieces.flat_map(|s| s.split(" And ")).map(str::trim);
        let piece = pieces.find(|piece| matches_record(same, source, piece, part))?;
        let own = source != DrugSource::WhoPq;
        Some(if own { piece } else { part }.to_owned())
    })
}

/// The index's records whose name starts with the term's first word, by their name in lower case.
// A literal search for "insulin human zinc" excludes the very record "Insulin human (zinc)".
fn titles(leg: &Leg<'_>, term: &str) -> Option<Vec<(String, Record)>> {
    let Some(first) = term.split_whitespace().next() else {
        return Some(Vec::new());
    };
    let rows = ddinter::search(leg, first).ok()?;
    let rows = rows.value.iter().filter_map(Record::header);
    let mut titles: Vec<_> = rows.map(|r| (r.name.to_lowercase(), r)).collect();
    titles.sort_by(|a, b| a.0.cmp(&b.0));
    Some(titles)
}

/// The record of a term in the index. A shared prefix alone never identifies a drug: it takes the
/// whole name, a whole form of it, or a name that the sources state as one drug with it. `part` is
/// the name asked for; its other forms are offered.
fn family(cx: &Ctx<'_>, leg: &Leg<'_>, term: &str, part: &str) -> Identity {
    let Some(titles) = titles(leg, term) else {
        return Identity::Unknown;
    };
    let rows = |found: Vec<&(String, Record)>| found.into_iter().map(|(_, r)| r.clone()).collect();
    let Some(base) = titles
        .iter()
        .filter_map(|(title, _)| {
            let root = root_name(title);
            (root == term || form_matches(title, term)).then_some(root)
        })
        .min_by_key(|root| root.len())
    else {
        let longer = titles.iter().filter(|(title, _)| DrugNameMatch::extends(title, term));
        let longer: Vec<_> = longer.collect();
        let same = |row: &&&(String, Record)| cx.stated_forms(&row.0, term);
        let tied: Vec<_> = longer.iter().filter(same).copied().collect();
        return match tied.as_slice() {
            [(_, only)] => Identity::Found(only.clone()),
            [] if term != part || longer.is_empty() => Identity::Missing,
            [] => Identity::Choices(rows(longer)),
            _ => Identity::Choices(rows(tied)),
        };
    };
    let members: Vec<_> = titles
        .iter()
        .filter(|(title, _)| root_name(title) == base)
        .collect();
    let exact: Vec<_> = members
        .iter()
        .filter(|(title, _)| form_matches(title, term))
        .collect();
    let selected = match exact.as_slice() {
        [only] => Some(*only),
        [] if term == base => {
            let removed = part.strip_prefix(base).unwrap_or_default();
            let conflict = members.iter().any(|(title, _)| {
                let Some((_, form)) = title.split_once('(') else {
                    return false;
                };
                form.trim_end_matches(')')
                    .split_whitespace()
                    .any(|word| removed.split_whitespace().any(|w| w == word))
            });
            match members.as_slice() {
                _ if conflict => None,
                [only] if ddinter::is_route(&only.0) => Some(only),
                _ => members.iter().find(|(title, _)| title == base),
            }
        }
        _ => None,
    };
    if let Some((_, record)) = selected {
        let mut chosen = record.clone();
        chosen.others = members
            .iter()
            .filter(|(_, r)| r.id != chosen.id)
            .map(|(_, r)| r.name.clone())
            .collect();
        return Identity::Found(chosen);
    }
    Identity::Choices(rows(members.into_iter().take(5).collect()))
}

/// The records whose names the asked one begins with. No source states that they are its drug, so
/// they are offered.
pub(super) fn shorter(cx: &Ctx<'_>, part: &str) -> Vec<Record> {
    let found = on_leg(cx, |leg| titles(leg, part)).unwrap_or_default();
    found
        .into_iter()
        .filter(|(title, _)| DrugNameMatch::extends(part, title))
        .map(|(_, record)| record)
        .collect()
}

fn root_name(title: &str) -> &str {
    title
        .split_once('(')
        .map_or(title, |(base, _)| base.trim_end())
}

fn form_matches(title: &str, term: &str) -> bool {
    if title == term || title.replace(['(', ')'], "") == term {
        return true;
    }
    // The qualifier can repeat the last word, as in "Insulin aspart
    // (aspart protamine)". Keep the rest of the qualifier in full.
    let Some((base, form)) = title.split_once(" (") else {
        return false;
    };
    let Some(last) = base.split_whitespace().last() else {
        return false;
    };
    form.trim_end_matches(')')
        .strip_prefix(last)
        .is_some_and(|rest| {
            (rest.is_empty() || rest.starts_with(' ')) && term.strip_prefix(base) == Some(rest)
        })
}

/// A name as written and as a directory inverts it.
fn written(name: &str) -> impl Iterator<Item = String> {
    let lower = name.to_lowercase();
    let inverted = lower.split_once(", ").map(|(head, tail)| format!("{tail} {head}"));
    std::iter::once(lower).chain(inverted)
}

fn local_record(
    cx: &Ctx<'_>,
    leg: &Leg<'_>,
    vocabulary: &[Vec<String>],
    part: &str,
) -> Identity {
    let text = part.to_lowercase();
    let own = |names: &&Vec<String>| names.iter().any(|n| DrugNameMatch::same_identity(n, part));
    let stated = vocabulary.iter().filter(own).flatten();
    let stated = stated.flat_map(|name| written(name));
    let typed = written(&text).chain([text.replace(' ', "")]).chain(stated).collect();
    let mut seen = std::collections::BTreeSet::new();
    let mut find = |terms: Vec<String>| {
        for term in terms {
            if seen.insert(term.clone()) {
                match family(cx, leg, &term, &text) {
                    Identity::Missing => (),
                    hit => return hit,
                }
            }
        }
        Identity::Missing
    };
    // The index can hold the drug that the name is a salt of, or either under another name of its
    // molecule: risedronate sodium as risedronic acid.
    let of = |name: &str| -> Vec<String> {
        let names = cx.molecule_names(name);
        names.iter().flat_map(|name| written(name)).collect()
    };
    match find(typed) {
        Identity::Missing => match cx.base_drug(&text) {
            Some(base) => match find(written(&base).chain(of(&base)).collect()) {
                Identity::Missing => find(of(&text)),
                hit => hit,
            },
            None => find(of(&text)),
        },
        hit => hit,
    }
}

// A directory may write the same name both ways (potassium phosphate,
// dibasic). Preserve the whole name before comparing formulations. Otherwise
// stripping both salt words can leave just "dibasic" as an offered drug.
pub(super) fn align_names(sets: &mut [Vec<String>]) {
    let inverted: std::collections::BTreeMap<_, _> = sets
        .iter()
        .flatten()
        .filter_map(|name| {
            name.split_once(", ")
                .map(|(head, tail)| (format!("{tail} {head}"), name.clone()))
        })
        .collect();
    for part in sets.iter_mut().flatten() {
        if let Some(name) = inverted.get(part) {
            part.clone_from(name);
        }
    }
}

pub(in crate::drug::aliases) fn local(
    cx: &Ctx<'_>,
    part: &str,
    vocabulary: &[Vec<String>],
) -> Identity {
    on_leg(cx, |leg| local_record(cx, leg, vocabulary, part))
}

fn on_leg<T>(cx: &Ctx<'_>, read: impl FnOnce(&Leg<'_>) -> T) -> T {
    let command = cx.fetch.command_deadline(cx.budget);
    let leg = cx.fetch.leg(&ddinter::SPEC, command.deadline());
    let found = read(&leg);
    let remaining = leg.command_remaining();
    leg.finish();
    command.finish(remaining);
    found
}

/// Classify a DDInter record reached through a non-official alias from another source. Look up the
/// listed name at ChEMBL as well: the same record, or names that the sources state as one drug,
/// mean the same drug, a distinct record another substance, and a missing or failed lookup leaves
/// the check unsettled rather than claiming they differ.
pub(in crate::drug::aliases) fn classify_alias(
    cx: &Ctx<'_>,
    input: &str,
    alias: &str,
    stated: &crate::drug::aliases::alias_lookup::Stated,
    evidence: &mut crate::drug::aliases::name_evidence::Evidence,
) -> AliasOutcome {
    let record = match local(cx, alias, &[]) {
        Identity::Found(record) if cx.stated_forms(&record.name, alias) => record,
        _ => return AliasOutcome::None,
    };
    let asked = if stated.source == DrugSource::Chembl {
        Some(stated.id.to_string())
    } else {
        chembl_id(cx, input, evidence)
    };
    let listed = asked
        .as_deref()
        .and_then(|_| chembl_id(cx, alias, evidence));
    let source = stated.source;
    match (asked.as_deref(), listed.as_deref()) {
        (Some(a), Some(b)) if a.eq_ignore_ascii_case(b) => AliasOutcome::Same,
        (Some(_), Some(_)) if cx.stated_same(input, &record.name) => AliasOutcome::Same,
        (Some(_), Some(_)) => {
            AliasOutcome::Neighbour(Neighbour::OtherSubstance { record, source })
        }
        _ => AliasOutcome::Neighbour(Neighbour::Unchecked { record, source }),
    }
}

fn chembl_id(
    cx: &Ctx<'_>,
    term: &str,
    evidence: &mut crate::drug::aliases::name_evidence::Evidence,
) -> Option<String> {
    if cx.fetch.disabled(DrugSource::Chembl.source())
        || cx.fetch.disabled(DrugSource::Mychem.source())
    {
        return None;
    }
    let text = crate::next::checked(
        biodata::Text::new(term),
        DrugSource::Chembl.source(),
        &mut evidence.problems,
    )?;
    let copy = crate::drug::search_names::chembl_copy(cx, &text);
    evidence.observe_sources(copy.evidence, DrugSource::Mychem, copy.molecules.is_none());
    evidence.problems.extend(copy.problems);
    evidence.local = evidence.local.or(copy.error.and_then(crate::status::local));
    let molecules = copy.molecules?;
    let rows: Vec<_> = molecules
        .iter()
        .map(|m| (m.id(), m.preferred(), m.official()))
        .collect();
    select_chembl_id(&rows, term).map(str::to_owned)
}

pub(in crate::drug) fn select_chembl_id<'a>(
    records: &[(&'a str, &[String], &[String])],
    term: &str,
) -> Option<&'a str> {
    let own: Vec<_> = records
        .iter()
        .filter(|(_, preferred, _)| {
            preferred
                .iter()
                .any(|n| DrugNameMatch::same_identity(n, term))
        })
        .collect();
    if !own.is_empty() {
        return match own.as_slice() {
            [(id, _, _)] => Some(*id),
            _ => None,
        };
    }
    let official: Vec<_> = records
        .iter()
        .filter(|(_, _, official)| {
            official
                .iter()
                .any(|n| DrugNameMatch::same_identity(n, term))
        })
        .collect();
    if !official.is_empty() {
        return match official.as_slice() {
            [(id, _, _)] => Some(*id),
            _ => None,
        };
    }
    match records {
        [(id, _, _)] => Some(*id),
        _ => None,
    }
}

impl Name {
    pub(super) fn resolve_parts(
        &mut self,
        cx: &Ctx<'_>,
        source: DrugSource,
        vocabulary: &[Vec<String>],
    ) {
        if source != DrugSource::Ddinter || self.basis == super::Basis::Description {
            return;
        }
        let several = self.ingredients.len() > 1 && self.basis != super::Basis::Line;
        // These bowel preparations contain PEG 3350 with three or four
        // electrolytes. Require the entire set and a matching local record.
        let electrolytes = several
            && matches!(
                self.ingredients
                    .iter()
                    .map(String::as_str)
                    .collect::<Vec<_>>()
                    .as_slice(),
                [
                    "polyethylene glycol 3350",
                    "potassium chloride",
                    "sodium bicarbonate",
                    "sodium chloride"
                ] | [
                    "polyethylene glycol 3350",
                    "potassium chloride",
                    "sodium bicarbonate",
                    "sodium chloride",
                    "sodium sulfate" | "sodium sulfate anhydrous"
                ]
            );
        for part in &mut self.ingredients {
            let mut found = local(cx, part, vocabulary);
            if electrolytes
                && part == "polyethylene glycol 3350"
                && let Identity::Found(record) = &found
                && let Some(title) = record.others.iter().find(|s| {
                    s.eq_ignore_ascii_case("polyethylene glycol (3350 with electrolytes)")
                })
                && let combined @ Identity::Found(_) = local(cx, title, vocabulary)
            {
                found = combined;
            }
            match found {
                Identity::Found(record) => {
                    let term = record.name.to_lowercase();
                    if several
                        && (term == part.replace(' ', "") || cx.stated_forms(part, &term))
                    {
                        *part = term;
                    }
                    self.resolved.insert(part.clone(), record);
                }
                Identity::Choices(rows) => {
                    self.choices.insert(part.clone(), rows);
                }
                Identity::Unknown => self.failed = true,
                Identity::Missing => (),
            }
        }
        self.ingredients.dedup();
    }
}
