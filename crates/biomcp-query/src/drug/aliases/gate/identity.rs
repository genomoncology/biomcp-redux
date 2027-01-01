//! Resolve a whole ingredient against the selected source. DDInter has a local
//! name index. At remote sources only the records already read can attest a match.
use super::{Name, matches_record, salt_base};
use crate::Ctx;
use biodata::DrugId;
use biomcp_adapters::ddinter;
use biomcp_fetch::Leg;
use biomcp_types::{DrugHeader, DrugSource};

#[derive(Clone, Debug)]
pub(in crate::drug::aliases) struct Record {
    pub id: Option<DrugId>,
    pub name: String,
    pub others: Vec<String>,
}

#[derive(Clone, Debug)]
pub(in crate::drug::aliases) enum Neighbour {
    /// Another salt of the same active part (e.g. lithium citrate -> Lithium carbonate).
    OtherSalt { record: Record, active: String },
    /// The only ordinary salt DDInter holds for a bare mineral (e.g. lithium -> Lithium carbonate).
    OnlySalt { record: Record, mineral: String },
    /// Another substance listed alongside the asked name, confirmed by a distinct ChEMBL record.
    OtherSubstance { record: Record, source: DrugSource },
    /// A name listed by another source whose ChEMBL identity could not be checked.
    Unchecked { record: Record, source: DrugSource },
}

impl Neighbour {
    pub(super) fn record(&self) -> &Record {
        match self {
            Self::OtherSalt { record, .. }
            | Self::OnlySalt { record, .. }
            | Self::OtherSubstance { record, .. }
            | Self::Unchecked { record, .. } => record,
        }
    }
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

pub(super) enum Lookup<'a> {
    Local(&'a Leg<'a>, &'a [Vec<String>]),
    Page(DrugSource, &'a [Record]),
}

pub(in crate::drug::aliases) enum Identity {
    Found(Record),
    Choices(Vec<Record>),
    Missing,
    Unknown,
}

/// The same choice supplies the retry, the coverage comparison and the next call.
pub(super) fn resolve(source: Lookup<'_>, part: &str) -> Identity {
    match source {
        Lookup::Page(source, records) => {
            let base = salt_base(part).unwrap_or(part);
            for record in records {
                for piece in record.name.split(['+', '/']).flat_map(|s| s.split(" And ")) {
                    let piece = piece.trim();
                    if matches_record(source, piece, part)
                        || (base != part && matches_record(source, piece, base))
                        || (source == DrugSource::WhoEml
                            && base
                                .strip_suffix(" disoproxil")
                                .is_some_and(|n| matches_record(source, piece, n)))
                    {
                        return Identity::Found(Record {
                            id: record.id.clone(),
                            others: Vec::new(),
                            name: if source == DrugSource::WhoPq {
                                part
                            } else {
                                piece
                            }
                            .to_owned(),
                        });
                    }
                }
            }
            Identity::Unknown
        }
        Lookup::Local(leg, vocabulary) => local_record(leg, vocabulary, part),
    }
}

// A literal search for "insulin human zinc" excludes the very record
// "Insulin human (zinc)". Read the family by its first word and require a
// whole base or whole form below. A shared prefix alone never identifies a drug.
fn family(leg: &Leg<'_>, term: &str, mineral_list: bool) -> Identity {
    let Some(first) = term.split_whitespace().next() else {
        return Identity::Missing;
    };
    let rows = match ddinter::search(leg, first) {
        Ok(rows) => rows,
        Err(_) => return Identity::Unknown,
    };
    let titles: Vec<_> = rows
        .value
        .iter()
        .filter_map(Record::header)
        .map(|r| (r.name.to_lowercase(), r))
        .collect();
    if mineral_list && let Some(salts) = mineral_salts(term, &titles) {
        return salts;
    }
    let terms: Vec<_> = std::iter::successors(Some(term), |t| shorter(t)).collect();
    let Some(base) = titles
        .iter()
        .filter_map(|(title, _)| {
            let root = root_name(title);
            (terms.contains(&root) || form_matches(title, term)).then_some(root)
        })
        .min_by_key(|root| root.len())
    else {
        let single: Vec<_> = titles
            .iter()
            .filter(|(title, _)| ddinter::matches_name(title, term))
            .collect();
        if let [(_, record)] = single.as_slice() {
            return Identity::Found(record.clone());
        }
        return Identity::Missing;
    };
    let mut members: Vec<_> = titles
        .iter()
        .filter(|(title, _)| root_name(title) == base)
        .collect();
    members.sort_by(|a, b| a.0.cmp(&b.0));
    let exact: Vec<_> = members
        .iter()
        .filter(|(title, _)| form_matches(title, term))
        .collect();
    let selected = match exact.as_slice() {
        [only] => Some(*only),
        [] if terms.contains(&base) => {
            let removed = term.strip_prefix(base).unwrap_or_default();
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
    Identity::Choices(
        members
            .into_iter()
            .take(5)
            .map(|(_, r)| r.clone())
            .collect(),
    )
}

fn mineral_salts(term: &str, titles: &[(String, Record)]) -> Option<Identity> {
    // A bare metal or mineral without an exact record of its own lists every
    // salt DDInter holds instead of opening one salt as complete.
    if !ddinter::is_mineral(term) || titles.iter().any(|(title, _)| title == term) {
        return None;
    }
    let prefix = format!("{term} ");
    let mut salts: Vec<_> = titles
        .iter()
        .filter(|(title, _)| title.starts_with(&prefix))
        .collect();
    salts.sort_by(|a, b| a.0.cmp(&b.0));
    if salts.is_empty() {
        return None;
    }
    Some(Identity::Choices(
        salts.into_iter().map(|(_, r)| r.clone()).collect(),
    ))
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

fn local_record(leg: &Leg<'_>, vocabulary: &[Vec<String>], part: &str) -> Identity {
    let text = part.to_lowercase();
    let mut terms = vec![text.clone()];
    let base = std::iter::successors(Some(text.as_str()), |t| shorter(t))
        .last()
        .unwrap_or(&text);
    if let Some((head, tail)) = base.split_once(", ") {
        terms.push(format!("{tail} {head}"));
    }
    if base.contains(' ') {
        terms.push(base.replace(' ', ""));
    }
    if let Some(other) = alternate(base) {
        if let Some(suffix) = text.strip_prefix(base).filter(|s| !s.is_empty()) {
            terms.push(format!("{other}{suffix}"));
        }
        terms.push(other.to_owned());
    }
    for names in vocabulary {
        if names.iter().any(|n| {
            biomcp_types::DrugNameMatch::same_identity(n, base)
                || biomcp_types::DrugNameMatch::same_identity(n, part)
        }) {
            for name in names {
                let lower = name.to_lowercase();
                if let Some((head, tail)) = lower.split_once(", ") {
                    terms.push(format!("{tail} {head}"));
                }
                if let Some(other) = alternate(&lower) {
                    terms.push(other.to_owned());
                }
                terms.push(lower);
            }
        }
    }
    let mut seen = std::collections::BTreeSet::new();
    for term in terms {
        if seen.insert(term.clone()) {
            match family(leg, &term, term == text) {
                Identity::Missing => (),
                hit => return hit,
            }
        }
    }
    Identity::Missing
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

// Additional forms observed in the FDA prescription product file. Remove one
// suffix at a time, so magnesium sulfate heptahydrate retains magnesium sulfate.
fn shorter(term: &str) -> Option<&str> {
    let (head, last) = term.rsplit_once(' ')?;
    if matches!(
        term,
        "dibasic potassium phosphate" | "monobasic potassium phosphate"
    ) {
        return None;
    }
    let water = (last.ends_with("hydrate") || last == "anhydrous")
        && biomcp_types::DrugNameMatch::SALT_OR_ESTER_WORDS.contains(&last);
    if water
        || salt_base(term).is_some()
        || matches!(
            last,
            "benzoate"
                | "cilexetil"
                | "cypionate"
                | "decanoate"
                | "dipropionate"
                | "enanthate"
                | "ethanolate"
                | "furoate"
                | "hcl"
                | "hemipentahydrate"
                | "heptahydrate"
                | "hydrate"
                | "medoxomil"
                | "monopotassium"
                | "palmitate"
                | "pidolate"
                | "propanediol"
                | "propionate"
                | "terephthalate"
                | "trifenatate"
                | "undecanoate"
                | "valerate"
                | "zinc"
        )
    {
        return Some(head.trim_end_matches(','));
    }
    None
}

// The directory names these forms separately. Require the entire name and
// verify the alternative in the installed index. Never infer a parent from
// a shared prefix (in particular for insulins and antibody conjugates).
fn alternate(name: &str) -> Option<&'static str> {
    Some(match name {
        "hyaluronidase (human recombinant)" => "hyaluronidase",
        "pancrelipase amylase" | "pancrelipase lipase" | "pancrelipase protease" => "pancrelipase",
        "azilsartan kamedoxomil" => "azilsartan medoxomil",
        "clavulanate" => "clavulanic acid",
        "levomefolate" => "levomefolic acid",
        "risedronate" => "risedronic acid",
        "sodium picosulfate" => "picosulfuric acid",
        "dextrose" => "dextrose, unspecified form",
        "potassium phosphate, monobasic" | "monobasic potassium phosphate" => {
            "monopotassium phosphate"
        }
        "anhydrous citric acid" => "citric acid",
        "trisodium citrate" | "sodium citrate, unspecified form" => "sodium citrate",
        // ATC and INN spellings on the same ChEMBL records in MyChem.
        // A product-only hit need not have opened the ingredient's card.
        "aspirin" => "acetylsalicylic acid", // CHEMBL25
        "pyrilamine" => "mepyramine",        // CHEMBL511
        _ => return None,
    })
}

pub(in crate::drug::aliases) fn local(
    cx: &Ctx<'_>,
    part: &str,
    vocabulary: &[Vec<String>],
) -> Identity {
    let command = cx.fetch.command_deadline(cx.budget);
    let leg = cx.fetch.leg(&ddinter::SPEC, command.deadline());
    let found = resolve(Lookup::Local(&leg, vocabulary), part);
    let remaining = leg.command_remaining();
    leg.finish();
    command.finish(remaining);
    found
}

/// Classify a DDInter record reached through a non-official alias from another source.
/// Look up the listed name at ChEMBL as well: the same record means the same drug, a
/// distinct record means another substance (or another salt of the same active part),
/// and a missing or failed lookup leaves the check unsettled rather than claiming they differ.
pub(in crate::drug::aliases) fn classify_alias(
    cx: &Ctx<'_>,
    input: &str,
    alias: &str,
    stated: &crate::drug::aliases::alias_lookup::Stated,
    evidence: &mut crate::drug::aliases::name_evidence::Evidence,
) -> AliasOutcome {
    match local(cx, alias, &[]) {
        Identity::Found(record) if ddinter::matches_name(&record.name, alias) => {
            let asked = if stated.source == DrugSource::Chembl {
                Some(stated.id.to_string())
            } else {
                chembl_id(cx, input, evidence)
            };
            let listed = asked
                .as_deref()
                .and_then(|_| chembl_id(cx, alias, evidence));
            match (asked.as_deref(), listed.as_deref()) {
                (Some(a), Some(b)) if a.eq_ignore_ascii_case(b) => AliasOutcome::Same,
                (Some(_), Some(_)) => match shared_salt_base(input, &record.name) {
                    Some(active) => {
                        AliasOutcome::Neighbour(Neighbour::OtherSalt { record, active })
                    }
                    None => AliasOutcome::Neighbour(Neighbour::OtherSubstance {
                        record,
                        source: stated.source,
                    }),
                },
                _ => match shared_salt_base(input, &record.name) {
                    Some(active) => {
                        AliasOutcome::Neighbour(Neighbour::OtherSalt { record, active })
                    }
                    None => AliasOutcome::Neighbour(Neighbour::Unchecked {
                        record,
                        source: stated.source,
                    }),
                },
            }
        }
        Identity::Found(record) => match shared_salt_base(input, &record.name) {
            Some(active) => AliasOutcome::Neighbour(Neighbour::OtherSalt { record, active }),
            None => AliasOutcome::None,
        },
        Identity::Choices(mut rows) if rows.len() == 1 => {
            let Some(record) = rows.pop() else {
                return AliasOutcome::None;
            };
            match shared_salt_base(input, &record.name) {
                Some(active) => AliasOutcome::Neighbour(Neighbour::OtherSalt { record, active }),
                None => AliasOutcome::None,
            }
        }
        _ => AliasOutcome::None,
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
                .any(|n| biomcp_types::DrugNameMatch::same_identity(n, term))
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
                .any(|n| biomcp_types::DrugNameMatch::same_identity(n, term))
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

/// Whether `record_name` is an ordinary salt of `mineral` using the shared salt word list
/// (e.g. `Lithium carbonate` for `lithium`, not `Strontium chloride Sr-89` for `strontium`).
pub(in crate::drug) fn is_ordinary_salt(mineral: &str, record_name: &str) -> bool {
    ddinter::is_mineral(mineral)
        && biomcp_types::DrugNameMatch::salt_form_base(record_name)
            .is_some_and(|base| biomcp_types::DrugNameMatch::same_identity(base, mineral))
}

pub(in crate::drug) fn shared_salt_base(asked: &str, candidate: &str) -> Option<String> {
    let a = salt_counterion_base(asked)?;
    let b = salt_counterion_base(candidate)?;
    (a == b && !asked.eq_ignore_ascii_case(candidate)).then_some(a)
}

/// Strip optional trailing hydrate/anhydrous words, then one non-hydrate salt/ester word.
fn salt_counterion_base(name: &str) -> Option<String> {
    let text = name.trim().to_lowercase();
    let mut cur = text.as_str();
    while let Some((head, last)) = cur.rsplit_once(' ') {
        if (last.ends_with("hydrate") || last == "anhydrous")
            && biomcp_types::DrugNameMatch::SALT_OR_ESTER_WORDS.contains(&last)
        {
            cur = head.trim_end_matches([',', ' ']);
        } else {
            break;
        }
    }
    let (head, last) = cur.rsplit_once(' ')?;
    let is_water = last.ends_with("hydrate") || last == "anhydrous";
    let is_salt = !is_water && biomcp_types::DrugNameMatch::SALT_OR_ESTER_WORDS.contains(&last);
    let head = head.trim_end_matches([',', ' ']);
    (is_salt && !head.is_empty() && !matches!(head, "sodium" | "ammonium")).then(|| head.to_owned())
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
                        && (term == part.replace(' ', "") || salt_base(part) == Some(term.as_str()))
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
