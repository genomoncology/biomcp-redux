//! Resolve drug names to exact source records.
mod composition;
mod mixtures;
mod ranking;
pub(crate) use composition::IngredientScope;
pub(super) use ranking::{NAME_CAP, discovery_window};
#[path = "name_pages.rs"]
mod name_pages;
mod named;
mod products;
#[cfg(test)]
mod rules_tests;
use super::search_names::{GUESSED, NAME_ROWS};
use crate::{Ctx, Outcome, status};
use biodata::Text;
use biomcp_adapters::purple_book::CberProduct;
use biomcp_fetch::{Deadline, RequestError};
use biomcp_types::{
    DrugGet, DrugHeader, DrugNameMatch, DrugSearch, DrugSection, DrugSource, Reason, ReplyData,
    SourceOutcome, SourceState, Status,
};
pub(super) use mixtures::lined;
pub(super) use named::{
    Rank, applications, carry, get, get_parts, get_parts_and_line, get_with_name_state,
    header_name_resolution, lookup_deadline, mychem_not_found, within,
};
pub(super) use products::{coded, get_direct_with_name_state};
/// What MyChem's name read says about a brand, for the combination and product-line rules.
#[derive(Default)]
struct ProductEvidence {
    /// The name found no drug record, only product rows or none.
    products_only: bool,
    /// The one ingredient set of two or more the product rows sold under the name give.
    stated: Option<Vec<String>>,
    /// The different ingredient sets of products sold as the name (1428 review), and of those
    /// sold under it with longer names when none is sold exactly as it (1440).
    line: Option<mixtures::ProductLine>,
}

impl ProductEvidence {
    fn of(names: &ranking::MychemNames, typed: &str) -> Self {
        Self {
            products_only: names.products_only(),
            stated: mixtures::stated(names, typed),
            line: mixtures::product_line(names, typed),
        }
    }
}

struct Candidates {
    discovery: Outcome,
    candidates: Vec<(Rank, DrugHeader)>,
    mychem: Option<ranking::MychemNames>,
}

/// The typed name and source stay attached to the evidence for both record
/// selection and search. Projecting names never authorizes another read.
pub(super) struct ResolvedDrug<'a, E> {
    pub(super) typed: &'a Text,
    pub(super) source: DrugSource,
    pub(super) evidence: E,
    pub(super) unfinished: Option<&'static str>,
}

impl<'a> ResolvedDrug<'a, Candidates> {
    fn discover(
        cx: &Ctx<'_>,
        (query, queries): (&'a DrugGet, &[DrugGet]),
        search: &DrugSearch,
        product: Option<CberProduct>,
    ) -> Self {
        let resolved = |discovery, candidates, mychem| Self {
            typed: query.input(),
            source: query.source(),
            unfinished: None,
            evidence: Candidates {
                discovery,
                candidates,
                mychem,
            },
        };
        let approvals = queries
            .iter()
            .any(|part| part.sections().contains(&DrugSection::Approvals));
        let (out, mut candidates) = match query.source() {
            DrugSource::Drugsfda => name_pages::fda(cx, query.input(), search, approvals),
            DrugSource::OpenfdaLabel => name_pages::label(cx, query, search, product),
            DrugSource::Mychem => {
                let (out, names) = ranking::read_records(cx, query, search);
                return resolved(out, names.candidates(), Some(names));
            }
            DrugSource::Chembl => name_pages::chembl(cx, query, search),
            DrugSource::Ema => name_pages::ema(cx, query, search),
            _ => name_pages::discover(cx, search),
        };
        if query.source() == DrugSource::Drugsfda {
            candidates.sort_by(|(a, _), (b, _)| fda_rank_order(a).cmp(&fda_rank_order(b)));
        } else {
            candidates.sort_by(|a, b| a.0.cmp(&b.0));
        }
        resolved(out, candidates, None)
    }
}

/// Product matches come before openFDA fallback matches; salt and ester forms retain the
/// generic tier in the existing FDA application order.
fn fda_rank_order(rank: &Rank) -> (u8, u8, u8, &str) {
    (rank.2, u8::from(rank.0 != 0), rank.1, &rank.4)
}

pub(super) struct RecordNames {
    pub(super) names: Vec<Text>,
    pub(super) preferred: Vec<String>,
    pub(super) official: Vec<String>,
    pub(super) record: String,
    pub(super) evidence: Vec<SourceOutcome>,
    pub(super) problems: Vec<biomcp_types::Problem>,
    pub(super) scope: IngredientScope,
}

pub(super) struct ProductNames {
    pub(super) ingredients: Vec<String>,
    pub(super) names: Vec<Text>,
    pub(super) evidence: Vec<SourceOutcome>,
    pub(super) problems: Vec<biomcp_types::Problem>,
}

pub(super) enum Decision {
    Names(RecordNames),
    /// Combination product established from MyChem product or component rows.
    Combination(ProductNames),
    /// Product line with multiple different active-ingredient sets; stays typed only.
    MultipleSets(Vec<SourceOutcome>),
    Ambiguous(Vec<SourceOutcome>),
    Failed(Vec<SourceOutcome>),
    Nothing,
    /// MyChem holds no row for the name at all.
    Unknown,
}

impl<'a> ResolvedDrug<'a, Decision> {
    #[expect(
        clippy::disallowed_methods,
        reason = "Times nested commands, which charge their own command clocks; it opens no leg (1038)"
    )]
    pub(super) fn search<'c>(
        cx: &Ctx<'c>,
        source: DrugSource,
        input: &'a Text,
        out: &mut Outcome,
        deadline: &mut Deadline<'c>,
    ) -> Self {
        let stage = cx.fetch.deadline(deadline.remaining());
        let started = stage.remaining();
        let lookup = within(cx, deadline.remaining());
        let result = if source == DrugSource::Mychem {
            // A quarter of the share stays for the phrase names, the fallback when the get fails.
            let get = within(cx, deadline.remaining() * 3 / 4);
            search_record(&get, input, out)
        } else if source == DrugSource::Chembl {
            (chembl(&lookup, input), None)
        } else {
            (card(&lookup, source, input, out), None)
        };
        *deadline = deadline.after_stage(started.saturating_sub(stage.remaining()));
        Self {
            typed: input,
            source,
            evidence: result.0,
            unfinished: result.1,
        }
    }
}

/// The record for the typed name and its names, and why, when the record read did not finish
/// (it ran out of time or a source failed), the names are the phrase request's guess.
/// Every read, the base molecule's included, shares one budget: `cx.budget` from the start, so
/// the lookup ends within `drug_name_lookup_seconds` however many reads a name takes.
fn search_record(
    cx: &Ctx<'_>,
    input: &Text,
    out: &mut Outcome,
) -> (Decision, Option<&'static str>) {
    let deadline = lookup_deadline(cx);
    let left = || within(cx, deadline.remaining());
    let read = phrase_read(&left(), input);
    match &read.result {
        Ok(mapped) if mapped.refusals != biomcp_adapters::Refusal::Refused => {
            let mut problems = mapped.problems.clone();
            match composition::classify(&mapped.value, input, &mut problems) {
                composition::PageIngredients::Combination { ingredients, names } => {
                    let carried = super::components(cx, &read.parent, false, false);
                    let evidence = std::iter::once(read.parent).chain(carried).collect();
                    return (
                        Decision::Combination(ProductNames {
                            ingredients,
                            names,
                            evidence,
                            problems,
                        }),
                        None,
                    );
                }
                composition::PageIngredients::MultipleSets => {
                    let carried = super::components(cx, &read.parent, false, false);
                    let evidence = std::iter::once(read.parent).chain(carried).collect();
                    return (Decision::MultipleSets(evidence), None);
                }
                composition::PageIngredients::Single | composition::PageIngredients::Unstated => {}
            }
        }
        Ok(_) => {}
        Err(_) => return (phrase_found(cx, read), None),
    }
    let (asked, one) = match phrase_target(&read) {
        Stated::One(key) => (key, true),
        // The molecule's record is the one get drug reaches for the name through the salt form,
        // so its own names answer, as they do on that path (1442).
        Stated::Molecule(key) => (key, false),
        Stated::Several => (input.clone(), false),
        // A name no row states, or a request that failed, is answered by the phrase read.
        Stated::None => return (phrase_found(cx, read), None),
    };
    match open_target(&left, &asked, input, out, true) {
        // One structure: the names its record's own row and its product rows state join the
        // record's, so a brand only a product row states, such as Ozempic for semaglutide, is
        // still searched. Another record of the same skeleton is another drug, as racepinephrine
        // is beside epinephrine, so its names stay out (1420 review).
        Settled::Names(found) if one => {
            let rows = phrase_found(cx, read.of_record(asked.as_str()));
            (joined(found, rows), None)
        }
        Settled::Names(found) => (found, None),
        Settled::Open { unfinished } => (phrase_found(cx, read), unfinished),
    }
}

/// The record's names, then each name the phrase read's rows add.
fn joined(mut record: Decision, rows: Decision) -> Decision {
    if let (Decision::Names(target), Decision::Names(extra)) = (&mut record, rows) {
        for name in extra.names {
            if !target
                .names
                .iter()
                .any(|known| biomcp_types::same_spelling(known.as_str(), name.as_str()))
            {
                target.names.push(name);
            }
        }
        for name in extra.official {
            if !target
                .official
                .iter()
                .any(|known| known.eq_ignore_ascii_case(&name))
            {
                target.official.push(name);
            }
        }
    }
    record
}

/// Why names came from the fallback: get drug's record read failed (1420 review).
pub(super) const UNREAD: &str = "name lookup failed";
/// Why names came from the fallback: the caller disabled MyChem, which holds get drug's
/// record (1416).
pub(super) const DISABLED: &str = "drug record source is disabled";
/// Why names came from the fallback in a replay: the record read has no recorded reply. Only
/// replay reaches this, and the case runner fails any step whose reply says it, so a recorded
/// case cannot pass on the fallback's names unnoticed (1420 review).
const UNRECORDED: &str = "name lookup has no recorded record read";

/// Whether a lookup notice says its names are the fallback's guess.
pub(crate) fn guessed(message: &str) -> bool {
    [GUESSED, UNREAD, UNRECORDED, DISABLED]
        .iter()
        .any(|why| message.contains(why))
}

/// The source reason a fallback note stands for.
pub(super) fn guess_reason(note: &str) -> Reason {
    match note {
        GUESSED => Reason::DeadlineExceeded,
        UNRECORDED => Reason::ReplayMiss,
        DISABLED => Reason::Disabled,
        _ => Reason::Unavailable,
    }
}

/// What a lookup notice adds when its names are the fallback's guess, so every page says why.
pub(super) fn guess_note(guessed: Option<&str>) -> String {
    guessed.map_or_else(String::new, |note| {
        format!(
            " The {note}: these are the names this source states for the typed name, and the \
             drug's other names may be missing."
        )
    })
}

/// What the get-drug read settled.
enum Settled {
    /// The record's names.
    Names(Decision),
    /// No settled record; why, when the read did not finish.
    Open { unfinished: Option<&'static str> },
}

fn open_target<'a>(
    left: &dyn Fn() -> Ctx<'a>,
    asked: &Text,
    input: &Text,
    out: &mut Outcome,
    salt: bool,
) -> Settled {
    let cx = &left();
    let Some(query) = crate::next::checked(
        DrugGet::named(asked.clone(), DrugSource::Mychem),
        DrugSource::Mychem.source(),
        &mut out.problems,
    ) else {
        return Settled::Open { unfinished: None };
    };
    // A structure's key is read as the native record it names; only a name goes through get
    // drug's name ranking. Reading an InChIKey as a name found no record, so every one-structure
    // name fell back to the phrase read's names (1420 review).
    let found = super::get(cx, &query);
    // A read that ran out of time or failed leaves the record unsettled, not absent: the
    // phrase read's names are then a guess, and the search says partial (1420 review).
    // The shared deadline itself says a read ran out of time, however the read reports it.
    let unfinished =
        why_unfinished(&found.sources).or_else(|| left().budget.is_zero().then_some(GUESSED));
    // A replay missing any of the record read's replies has not shown what get drug opens.
    if unfinished == Some(UNRECORDED) {
        return Settled::Open { unfinished };
    }
    let ReplyData::DrugCard {
        body: Some(card), ..
    } = &found.body
    else {
        return Settled::Open { unfinished };
    };
    if found.status() != Status::Complete {
        // A record get drug could not settle is left to the phrase read, which says when the
        // name fits several drugs.
        return Settled::Open { unfinished };
    }
    let names = super::aliases::names(card);
    // A record of a salt form names it so in its own name or its first-ranked names, as
    // Coumadin's record does with "Warfarin sodium".
    let base = card
        .header
        .name
        .iter()
        .chain(card.official_names.iter())
        // Only the first-ranked name: a later synonym may be another drug's salt, as
        // polyestradiol phosphate is among estradiol's names (1420, the 1411 brand pairs).
        .chain(names.first().copied())
        .find_map(molecule)
        .filter(|base| {
            // A base record that lists its salts as synonyms is already the molecule.
            card.header
                .name
                .as_ref()
                .is_none_or(|own| !biomcp_types::same_spelling(own.as_str(), base.as_str()))
        });
    if salt
        && let Some(base) = base
        && let Some(based) = parent_target(left, base, input, out)
    {
        return based;
    }
    let preferred = names
        .first()
        .map(|name| name.to_string())
        .into_iter()
        .collect();
    let mut names: Vec<Text> = names.into_iter().cloned().collect();
    for brand in bracketed_brands(&names, card.header.name.as_ref()) {
        if !names
            .iter()
            .any(|name| biomcp_types::same_spelling(name.as_str(), brand.as_str()))
        {
            names.push(brand);
        }
    }
    let official = card.official_names.iter().map(Text::to_string).collect();
    let record = card.header.id.to_string();
    let found = with_other_names(
        (names, preferred, official),
        input,
        record,
        found.sources,
        found.problems,
    );
    if matches!(found, Decision::Names { .. }) {
        Settled::Names(found)
    } else {
        Settled::Open { unfinished: None }
    }
}

/// The base molecule's record for a salt record, or why its read did not finish; `None` when
/// the base was read and not found, so the salt record's names stand in.
fn parent_target<'a>(
    left: &dyn Fn() -> Ctx<'a>,
    base: Text,
    input: &Text,
    out: &mut Outcome,
) -> Option<Settled> {
    let read = phrase_read(&left(), &base);
    if let Some(why) = why_unfinished(std::slice::from_ref(&read.parent)) {
        return Some(Settled::Open {
            unfinished: Some(why),
        });
    }
    let asked = match phrase_target(&read) {
        Stated::One(key) | Stated::Molecule(key) => key,
        Stated::Several => base,
        Stated::None => return None,
    };
    match open_target(left, &asked, input, out, false) {
        Settled::Open { unfinished: None } => None,
        settled => Some(settled),
    }
}

/// The brands a record states only with its own name in brackets, as semaglutide's
/// "Ozempic (injectable semaglutide)": the bracket names this drug, so the brand alone is this
/// drug's name, and a search that skips bracketed names still searches it (1420 review).
fn bracketed_brands(names: &[Text], own: Option<&Text>) -> Vec<Text> {
    let Some(own) = own.map(|own| own.as_str().to_lowercase()) else {
        return Vec::new();
    };
    names
        .iter()
        .filter_map(|name| {
            let (brand, qualifier) = name.as_str().split_once(" (")?;
            let qualifier = qualifier.strip_suffix(')')?.to_lowercase();
            let names_own = qualifier
                .split(|c: char| !c.is_alphanumeric() && c != '-')
                .collect::<Vec<_>>()
                .windows(own.split(' ').count())
                .any(|words| words.join(" ") == own);
            // A bracket naming another drug too is a combination product's, not this drug's.
            let combined = [" and ", " with ", "/", "+", ","]
                .iter()
                .any(|joint| qualifier.contains(joint));
            (names_own && !combined && !brand.contains(['(', ')']))
                .then(|| Text::new(brand.trim()).ok())?
        })
        .collect()
}

/// Why a read left the record unsettled: it ran out of time, or a source failed.
fn why_unfinished(rows: &[biomcp_types::SourceOutcome]) -> Option<&'static str> {
    let reason = |reason| rows.iter().any(|row| row.reason == Some(reason));
    if reason(Reason::DeadlineExceeded) {
        Some(GUESSED)
    } else if reason(Reason::ReplayMiss) {
        Some(UNRECORDED)
    } else {
        rows.iter()
            .any(|row| row.state == SourceState::Failed)
            .then_some(UNREAD)
    }
}

/// The base molecule's name of a name given as a salt or ester form.
fn molecule(own: &Text) -> Option<Text> {
    super::search_names::salt_base(own.as_str()).and_then(|base| Text::new(base).ok())
}

/// What one phrase request says about the structures stating a name.
enum Stated {
    /// One structure states it: its MyChem key.
    One(Text),
    /// One molecule and its salt or ester forms state it, as melphalan flufenamide and its
    /// hydrochloride state Pepaxto: the molecule's MyChem key.
    Molecule(Text),
    /// Several structures state it, or more rows than one page, so get drug's ranking decides.
    Several,
    /// No row states it, or the request failed.
    None,
}

fn structure_count(page: &biomcp_adapters::mychem::NamePage) -> usize {
    page.records
        .iter()
        .filter_map(|row| row.structure())
        .collect::<std::collections::BTreeSet<_>>()
        .len()
}

fn phrase_target(read: &PhraseRead) -> Stated {
    let Ok(page) = &read.result else {
        return Stated::None;
    };
    if page.refusals == biomcp_adapters::Refusal::Refused {
        return Stated::None;
    }
    if u64::from(page.value.received) != page.value.total {
        return Stated::Several;
    }
    let rows = || {
        page.value
            .records
            .iter()
            .filter(|row| row.structure().is_some())
    };
    match (structure_count(&page.value), rows().next()) {
        (0, _) | (_, None) => Stated::None,
        (1, Some(row)) => Text::new(row.id()).map_or(Stated::None, Stated::One),
        _ => salt_family(rows()).map_or(Stated::Several, |key| {
            Text::new(key).map_or(Stated::Several, Stated::Molecule)
        }),
    }
}

/// The molecule's key when the rows are one molecule and salt or ester forms of it, each named
/// so: every other structure's main name is a salt form of the molecule's main name. A salt
/// record resolves to its molecule anyway (`based`), so reaching the molecule through get drug's
/// ranking and the salt's record only spends MyChem's paced reads on what this one read already
/// states: eight reads for Pepaxto, more than its share of the lookup fits (1442). Only main
/// names count, as for the salt rule: a synonym may be another drug's salt (1420).
fn salt_family<'a>(
    rows: impl Iterator<Item = &'a biomcp_adapters::mychem::NameRecord>,
) -> Option<&'a str> {
    let (forms, bases): (Vec<_>, Vec<_>) = rows.partition(|row| {
        row.preferred()
            .iter()
            .any(|name| super::search_names::salt_base(name).is_some())
    });
    let base = *bases.first()?;
    let one_base = bases.iter().all(|row| row.structure() == base.structure());
    let own = |name: &str| {
        base.preferred()
            .iter()
            .any(|main| biomcp_types::DrugNameMatch::same_identity(main, name))
    };
    let of_base = forms.iter().all(|row| {
        row.preferred()
            .iter()
            .all(|name| super::search_names::salt_base(name).is_some_and(own))
    });
    (one_base && of_base).then_some(base.id())
}

/// One phrase request for the rows stating a name, and its source row.
pub(super) struct PhraseRead {
    pub(super) input: Text,
    pub(super) result: Result<
        biomcp_adapters::Mapped<biomcp_adapters::mychem::NamePage>,
        biomcp_fetch::RequestError,
    >,
    pub(super) parent: biomcp_types::SourceOutcome,
}

impl PhraseRead {
    /// Only the rows of one record and the product rows, which describe no structure.
    fn of_record(mut self, key: &str) -> Self {
        if let Ok(page) = &mut self.result {
            page.value
                .records
                .retain(|row| row.id() == key || row.structure().is_none());
        }
        self
    }
}

pub(super) fn phrase_read(cx: &Ctx<'_>, input: &Text) -> PhraseRead {
    let command = cx.fetch.command_deadline(cx.budget);
    let leg = cx
        .fetch
        .leg(&biomcp_adapters::mychem::SPEC, command.deadline())
        .fresh(cx.fresh);
    let result = biomcp_adapters::mychem::name_records(&leg, input.as_str(), NAME_ROWS);
    let error = result.as_ref().err().copied();
    let remaining = leg.command_remaining();
    let parent = crate::status::source(DrugSource::Mychem.source(), leg.finish(), error);
    command.finish(remaining);
    PhraseRead {
        input: input.clone(),
        result,
        parent,
    }
}
/// The names a phrase read states. Product rows and stereo forms are not separate drugs, and
/// product rows give no names when the drug has rows of its own.
fn phrase_found(cx: &Ctx<'_>, read: PhraseRead) -> Decision {
    let (input, result, parent) = (read.input, read.result, read.parent);
    let input = &input;
    let error = result.as_ref().err().copied();
    let mapped = match result {
        Ok(mapped) => mapped,
        Err(_) => return failure(error, vec![parent]),
    };
    let carried = super::components(cx, &parent, false, false);
    let evidence: Vec<_> = std::iter::once(parent).chain(carried).collect();
    if mapped.refusals == biomcp_adapters::Refusal::Refused
        || u64::from(mapped.value.received) != mapped.value.total
    {
        return Decision::Failed(evidence);
    }
    if structure_count(&mapped.value) > 1 {
        return Decision::Ambiguous(evidence);
    }
    if mapped.value.total == 0 {
        return Decision::Unknown;
    }
    let Some(record) = mapped
        .value
        .records
        .iter()
        .find(|row| row.structure().is_some())
    else {
        return Decision::Nothing;
    };
    let record = record.id().to_owned();
    // A product row with no structure of its own never describes this drug.
    let drug_rows = || {
        mapped
            .value
            .records
            .iter()
            .filter(|row| row.structure().is_some())
    };
    let names = drug_rows()
        .flat_map(|row| row.names().iter().cloned())
        .collect();
    let preferred = drug_rows()
        .flat_map(|row| row.preferred().iter().cloned())
        .collect();
    let official = drug_rows()
        .flat_map(|row| row.official().iter().cloned())
        .collect();
    with_other_names(
        (names, preferred, official),
        input,
        record,
        evidence,
        mapped.problems,
    )
}

/// The ChEMBL molecules stating one name, read from MyChem's copy of ChEMBL.
pub(super) struct ChemblCopy {
    /// The molecules, or `None` when the read failed, was refused or was cut short.
    pub(super) molecules: Option<Vec<biomcp_adapters::mychem::ChemblRecord>>,
    pub(super) error: Option<RequestError>,
    /// MyChem as the source asked, then ChEMBL as the records' source.
    pub(super) evidence: Vec<SourceOutcome>,
    pub(super) problems: Vec<biomcp_types::Problem>,
}

/// Read the ChEMBL molecules stating the name from MyChem's copy of ChEMBL, in one request,
/// never from ChEMBL's own API.
pub(super) fn chembl_copy(cx: &Ctx<'_>, input: &Text) -> ChemblCopy {
    let command = cx.fetch.command_deadline(cx.budget);
    let leg = cx
        .fetch
        .leg(&biomcp_adapters::mychem::SPEC, command.deadline())
        .fresh(cx.fresh);
    let result = biomcp_adapters::mychem::chembl_names(&leg, input.as_str(), NAME_ROWS);
    let error = result.as_ref().err().copied();
    let remaining = leg.command_remaining();
    let parent = status::source(DrugSource::Mychem.source(), leg.finish(), error);
    command.finish(remaining);
    let copied = biomcp_adapters::registry::outcome(DrugSource::Chembl.source(), parent.status());
    let evidence = vec![parent, copied];
    let mapped = match result {
        Ok(mapped) => mapped,
        Err(_) => {
            return ChemblCopy {
                molecules: None,
                error,
                evidence,
                problems: Vec::new(),
            };
        }
    };
    let complete = mapped.refusals != biomcp_adapters::Refusal::Refused
        && u64::from(mapped.value.received) == mapped.value.total;
    ChemblCopy {
        molecules: complete.then_some(mapped.value.molecules),
        error,
        evidence,
        problems: mapped.problems,
    }
}

/// Read the ChEMBL molecule stating the name from MyChem's copy of ChEMBL. Like ChEMBL's own
/// exact-name filters, a name two molecules state gives no names.
fn chembl(cx: &Ctx<'_>, input: &Text) -> Decision {
    let copy = chembl_copy(cx, input);
    let Some(mut molecules) = copy.molecules else {
        return failure(copy.error, copy.evidence);
    };
    if molecules.len() > 1 {
        return Decision::Ambiguous(copy.evidence);
    }
    let Some(molecule) = molecules.pop() else {
        return Decision::Nothing;
    };
    let (id, names, preferred, official) = molecule.into_parts();
    with_other_names(
        (names, preferred, official),
        input,
        id,
        copy.evidence,
        copy.problems,
    )
}

/// Read one exact label record through the get drug path; label rows are products of one drug.
fn card(cx: &Ctx<'_>, source: DrugSource, input: &Text, out: &mut Outcome) -> Decision {
    let Some(query) = crate::next::checked(
        DrugGet::named(input.clone(), source),
        source.source(),
        &mut out.problems,
    ) else {
        return Decision::Nothing;
    };
    let found = get(cx, &query);
    if found
        .sources
        .iter()
        .any(|s| s.source == source.source() && s.state != SourceState::Ok)
    {
        let error = found.local;
        return failure(error, found.sources);
    }
    if found.dropped {
        return Decision::Failed(found.sources);
    }
    let ReplyData::DrugCard {
        body: Some(card), ..
    } = &found.body
    else {
        return Decision::Nothing;
    };
    let names = super::aliases::names(card);
    if !names
        .iter()
        .any(|name| DrugNameMatch::same_identity(name.as_str(), input.as_str()))
    {
        return Decision::Nothing;
    }
    let preferred = names
        .first()
        .map(|name| name.to_string())
        .into_iter()
        .collect();
    let names = names.into_iter().cloned().collect();
    let official = card.official_names.iter().map(Text::to_string).collect();
    let record = card.header.id.to_string();
    let scope = composition::card_scope(card);
    match with_other_names(
        (names, preferred, official),
        input,
        record,
        found.sources,
        found.problems,
    ) {
        Decision::Names(mut found) => {
            found.scope = scope;
            Decision::Names(found)
        }
        other => other,
    }
}

fn with_other_names(
    (names, preferred, official): (Vec<Text>, Vec<String>, Vec<String>),
    input: &Text,
    record: String,
    evidence: Vec<SourceOutcome>,
    problems: Vec<biomcp_types::Problem>,
) -> Decision {
    if names
        .iter()
        .all(|name| biomcp_types::same_spelling(name.as_str(), input.as_str()))
    {
        return Decision::Nothing;
    }
    Decision::Names(RecordNames {
        names,
        preferred,
        official,
        record,
        evidence,
        problems,
        scope: IngredientScope::Single,
    })
}

/// A lookup with no recording says nothing about its source; only replay reaches this.
fn failure(error: Option<RequestError>, evidence: Vec<SourceOutcome>) -> Decision {
    if error.and_then(status::reason) == Some(Reason::ReplayMiss)
        || evidence
            .iter()
            .any(|s| s.reason == Some(Reason::ReplayMiss))
    {
        return Decision::Nothing;
    }
    Decision::Failed(evidence)
}
