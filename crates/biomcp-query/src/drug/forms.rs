//! The one answer to "are these two names one drug" (1759). ChEMBL decides, where the base stands
//! in the form as a component of its own; where it is bound in, NCI must state it too; where
//! ChEMBL is silent, NCI decides. What one source states alone is offered, never merged. A form and
//! its own base are tied; two forms of one base never by that alone: edetate calcium disodium treats
//! lead poisoning, and edetate disodium in its place has killed.
use crate::{Ctx, Outcome, status};
use biodata::Text;
use biomcp_adapters::{mychem, ncit};
use biomcp_types::{
    DrugNameMatch, Reason, ReplyData, Request, Source, SourceOutcome, SourceStatus, StepKind,
};
#[expect(
    clippy::disallowed_types,
    reason = "One command's nested lookups share what the sources stated"
)]
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{Arc, Mutex, MutexGuard},
};

/// Most forms that one reply offers or names.
const SHOWN: usize = 5;
/// Most names whose first words one request asks for.
const ASKED: usize = 20;

/// What the sources state about two names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tie {
    /// One drug, by these sources.
    Same(&'static str),
    /// One source alone states it, or the structures differ in their isotopes.
    Offered(&'static str),
    None,
    /// A source that decides it could not be read.
    Unread,
}

/// What one command has read and decided about drug forms.
#[derive(Clone, Debug, Default)]
#[expect(
    clippy::disallowed_types,
    reason = "One command's nested lookups share what the sources stated"
)]
pub struct Forms(Arc<Mutex<State>>);

#[derive(Debug, Default)]
#[expect(
    clippy::disallowed_types,
    reason = "Each page of facts is read once and shared"
)]
struct State {
    /// ChEMBL's molecules by the phrase asked for; `None` when they could not be read.
    molecules: BTreeMap<String, Option<Arc<mychem::Molecules>>>,
    /// NCI's families by the name asked for.
    families: BTreeMap<String, Option<Arc<ncit::Families>>>,
    ties: BTreeMap<(String, String), Tie>,
    /// Form, base and who states it.
    stated: BTreeSet<(String, String, &'static str)>,
    /// Names offered, each with the asked name and who states it.
    offered: BTreeMap<String, (String, &'static str)>,
    /// The other forms of the asked form's drug, which are not searched with it, each with the
    /// asked name.
    others: BTreeMap<String, String>,
    /// Each asked name with the names of those other forms.
    apart: BTreeSet<(String, String)>,
    /// Names that a source returned and none ties to the asked one.
    near: BTreeSet<String>,
    sources: BTreeMap<Source, SourceOutcome>,
    used: bool,
}

fn key(name: &str) -> String {
    DrugNameMatch::identity_key(name)
}
fn first_word(name: &str) -> String {
    let word = name.split_whitespace().next().unwrap_or_default();
    word.trim_end_matches(',').to_lowercase()
}

/// The longer and the shorter of two names of which one begins with the other.
fn comparable<'a>(left: &'a str, right: &'a str) -> Option<(&'a str, &'a str)> {
    let pair = if DrugNameMatch::extends(left, right) {
        (left, right)
    } else if DrugNameMatch::extends(right, left) {
        (right, left)
    } else {
        return None;
    };
    (!mychem::joins_several(pair.0)).then_some(pair)
}

impl Forms {
    fn state(&self) -> MutexGuard<'_, State> {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Say in the reply which forms were searched as one drug, offer those that were not, and call
    /// it partial when it offers one or a source could not be read.
    pub(crate) fn report(&self, request: &Request, out: &mut Outcome) {
        let (stated, offered, others, near, sources) = {
            let mut state = self.state();
            if !std::mem::take(&mut state.used) {
                return;
            }
            (
                std::mem::take(&mut state.stated),
                std::mem::take(&mut state.offered),
                std::mem::take(&mut state.others),
                std::mem::take(&mut state.near),
                state.sources.clone(),
            )
        };
        if matches!(out.body, ReplyData::Usage(_)) || out.status() == biomcp_types::Status::Failed {
            return;
        }
        for (source, own) in sources {
            let failed = own.reason;
            let at = match out.sources.iter().position(|row| row.source == source) {
                Some(at) => at,
                None => {
                    out.sources.push(own);
                    out.sources.len() - 1
                }
            };
            if failed.is_some()
                && let Some(row) = out.sources.get_mut(at)
            {
                row.guide(
                    "It could not be read for the drug's salts and esters, so records under \
                     their names may be missing.",
                );
                let at = format!("/sources/{at}").parse();
                let at = at.unwrap_or_else(|_| biodata::text!("/sources"));
                status::item(out, true, false, true);
                status::missing(out, at, source, failed);
            }
        }
        let mut said: Vec<_> = stated
            .iter()
            .take(SHOWN)
            .map(|(form, base, by)| format!("{by} states {form} as a form of {base}."))
            .collect();
        let empty = out.status() == biomcp_types::Status::Absent;
        let own = request_name(request);
        let near = near.into_iter().filter(|_| empty).map(|name| {
            let why = format!("No source states {name} as a form of this drug.");
            (name, own.clone(), why)
        });
        let offers = offered.into_iter().map(|(name, (asked, by))| {
            let why = format!("{by} links {name} and {asked}, so {name} was not searched.");
            (name, Some(asked), why)
        });
        let offers: Vec<_> = offers.chain(near).take(SHOWN).collect();
        let more = others.len().saturating_sub(SHOWN);
        // It finds the same 472 trials for either edetate and for edetic acid, and 6 and 19 trials
        // without its own synonyms.
        let registry = !others.is_empty()
            && matches!(request, Request::SearchTrial(_))
            && out.sources.iter().any(|row| row.source == Source::Ctgov);
        let others = others.into_iter().take(SHOWN).map(|(name, asked)| {
            let why = format!(
                "{name} is another form of the drug that {asked} is a form of, so its names were \
                 not searched."
            );
            (name, Some(asked), why)
        });
        let open = offers.len();
        let mut calls = Vec::new();
        for (at, (name, asked, why)) in offers.into_iter().chain(others).enumerate() {
            if at < open {
                status::item(out, true, false, true);
            }
            said.push(why);
            let call = asked.and_then(|asked| renamed(request, &asked, &name));
            let source = [Source::Mychem];
            let step = |call| crate::next::Step::run(StepKind::Disambiguate, &source, call, false);
            calls.extend(call.map(step));
        }
        if more > 0 {
            said.push(format!("{more} more forms were not searched either."));
        }
        if registry {
            said.push(
                "ClinicalTrials.gov adds synonyms of its own, so trials of these forms can still be \
                 among the results."
                    .to_owned(),
            );
        }
        if !calls.is_empty() {
            said.push("See next for the calls.".to_owned());
        }
        out.next.extend(calls);
        if !said.is_empty()
            && let Some(row) = out
                .sources
                .iter_mut()
                .find(|row| row.source == Source::Mychem)
        {
            row.guide(said.join(" "));
        }
    }
}

/// The drug name that a drug request asks for.
fn request_name(request: &Request) -> Option<String> {
    match request {
        Request::GetDrug(query) => Some(query.input().to_string()),
        Request::SearchDrug(query) => query.query().map(Text::to_string),
        _ => None,
    }
}

/// The request with another drug's name in place of the asked one, from its first page.
fn renamed(request: &Request, asked: &str, name: &str) -> Option<Request> {
    let mut fields = serde_json::to_value(request).ok()?;
    for page in ["offset", "next_page", "name_snapshot"] {
        fields.as_object_mut()?.remove(page);
    }
    let typed = |value: &serde_json::Value| {
        let value = value.as_str();
        value.is_some_and(|value| value.eq_ignore_ascii_case(asked))
    };
    let mut changed = false;
    for value in fields.as_object_mut()?.values_mut() {
        let items = match value {
            serde_json::Value::Array(items) => items.iter_mut().collect(),
            value => vec![value],
        };
        for item in items.into_iter().filter(|item| typed(item)) {
            *item = name.into();
            changed = true;
        }
    }
    let renamed = serde_json::from_value(fields).ok();
    renamed.filter(|_| changed)
}

impl Ctx<'_> {
    /// Whether a source's name and the asked one are one drug. Only names of which one begins with
    /// the other are looked up; what isn't one drug is offered.
    pub(crate) fn same_drug(&self, value: &str, asked: &str) -> bool {
        if DrugNameMatch::same_identity(value, asked) {
            return true;
        }
        let Some((form, base)) = comparable(value, asked) else {
            return false;
        };
        let tie = self.tie(form, base);
        let mut state = self.forms.state();
        match tie {
            Tie::Same(by) => {
                let stated = (form.to_lowercase(), base.to_lowercase(), by);
                state.stated.insert(stated);
            }
            Tie::Offered(by) => {
                let offer = (asked.to_lowercase(), by);
                state.offered.insert(value.to_lowercase(), offer);
            }
            Tie::None => {
                state.near.insert(value.to_lowercase());
            }
            Tie::Unread => {}
        }
        matches!(tie, Tie::Same(_))
    }

    /// `same_drug` for names that aren't the reply's own, which offers nothing.
    pub(crate) fn stated_forms(&self, left: &str, right: &str) -> bool {
        DrugNameMatch::same_identity(left, right)
            || comparable(left, right).is_some_and(|(form, base)| self.stated_same(form, base))
    }

    /// The drug that each name is a salt or ester of, as imatinib is for imatinib mesylate: the
    /// shortest beginning of the name that the sources state as one drug with it.
    /// It offers nothing.
    pub(crate) fn base_drugs(&self, names: &[String]) -> Vec<Option<String>> {
        let names: Vec<_> = names.iter().map(String::as_str).collect();
        self.read_forms(&names);
        let begun = names.iter().map(|name| self.begun(name));
        begun
            .map(|ties| {
                let same = |(base, tie)| matches!(tie, Tie::Same(_)).then_some(base);
                ties.into_iter().find_map(same)
            })
            .collect()
    }

    /// `base_drug` for the name asked about: a drug that only one source states is offered.
    pub(crate) fn widened_drug(&self, name: &str) -> Option<String> {
        self.base_drug(name).or_else(|| {
            let offer = self
                .begun(name)
                .into_iter()
                .find_map(|(base, tie)| match tie {
                    Tie::Offered(by) => Some((base, by)),
                    _ => None,
                });
            if let Some((base, by)) = offer {
                let asked = (name.to_lowercase(), by);
                let mut state = self.forms.state();
                state.offered.insert(base.to_lowercase(), asked);
            }
            None
        })
    }

    /// The drug that a name is a salt or ester of.
    pub(crate) fn base_drug(&self, name: &str) -> Option<String> {
        let (base, tie) = self.begun(name).pop()?;
        let Tie::Same(by) = tie else {
            return None;
        };
        let stated = (name.to_lowercase(), base.to_lowercase(), by);
        self.forms.state().stated.insert(stated);
        Some(base)
    }

    /// How the name is tied to each shorter name that it begins with, up to the first that is one
    /// drug with it. ChEMBL has no molecule of most product names, so nothing is a form there.
    fn begun(&self, name: &str) -> Vec<(String, Tie)> {
        let words: Vec<_> = name.split_whitespace().collect();
        let mut ties = Vec::new();
        if words.len() < 2
            || mychem::joins_several(name)
            || self.named(name).is_none_or(|found| found.is_empty())
        {
            return ties;
        }
        for count in 1..words.len() {
            let base = words.get(..count).unwrap_or_default().join(" ");
            let tie = self.tie(name, &base);
            ties.push((base, tie));
            if matches!(tie, Tie::Same(_)) {
                break;
            }
        }
        ties
    }

    /// Whether the sources state both as one drug, whatever the names look like.
    pub(crate) fn stated_same(&self, left: &str, right: &str) -> bool {
        matches!(self.tie(left, right), Tie::Same(_))
    }

    /// Leave out of a record's names those of the drug's other forms, where the typed name is a form
    /// of the record's drug: metoprolol succinate isn't searched as metoprolol tartrate. They are
    /// named with their calls.
    pub(crate) fn without_other_forms(
        &self,
        typed: &Text,
        main: Option<&String>,
        mut names: Vec<Text>,
    ) -> Vec<Text> {
        let asked = typed.as_str();
        let page = self.molecules(&first_word(asked));
        let whole = page.as_ref().is_some_and(|page| page.whole);
        let page = if whole {
            page
        } else {
            self.molecules(&asked.to_lowercase())
        };
        let Some((page, main)) = page.zip(main) else {
            return names;
        };
        let own = page.carrying(asked);
        // The record is the typed form's own, or the typed name is the drug's.
        if own.is_empty() || own.iter().any(|own| own.carries(main)) {
            return names;
        }
        let mut others: Vec<(String, Vec<Text>)> = Vec::new();
        let mut add = |form: &str, carries: &dyn Fn(&str) -> bool| {
            let taken = |name: &&Text| carries(name.as_str());
            let taken: Vec<_> = names.iter().filter(taken).cloned().collect();
            if !taken.is_empty() {
                others.push((form.to_owned(), taken));
            }
        };
        let bases: Vec<String> = own
            .iter()
            .filter_map(|own| own.base())
            .map(str::to_owned)
            .collect();
        let by = if bases.is_empty() { "NCI" } else { "ChEMBL" };
        if bases.is_empty() {
            let asked = own.iter().filter_map(|own| own.names().next());
            let asked: Vec<_> = std::iter::once(typed.as_str()).chain(asked).collect();
            let family = self.read_families(&asked);
            for name in asked.iter().filter(|_| family.is_some()) {
                for (form, names) in family.iter().flat_map(|family| family.siblings(name)) {
                    add(form, &|name| {
                        names
                            .iter()
                            .any(|own| DrugNameMatch::same_identity(own, name))
                    });
                }
            }
        } else if let Some(family) = self.family(&bases) {
            let base = |row: &&mychem::Molecule| row.base().is_none();
            let kept: Vec<_> = family
                .rows
                .iter()
                .filter(base)
                .chain(own.iter().copied())
                .collect();
            for row in family
                .rows
                .iter()
                .filter(|row| !kept.iter().any(|kept| kept.is(row)))
            {
                let apart =
                    |name: &str| row.carries(name) && !kept.iter().any(|own| own.carries(name));
                add(row.names().next().unwrap_or_default(), &apart);
            }
        }
        let mut state = self.forms.state();
        if !others.is_empty() {
            let stated = (asked.to_lowercase(), main.to_lowercase(), by);
            state.stated.insert(stated);
        }
        for (form, taken) in others {
            state
                .others
                .insert(form.to_lowercase(), asked.to_lowercase());
            let taken = taken.iter().map(|name| (key(asked), key(name.as_str())));
            state.apart.extend(taken);
        }
        drop(state);
        names.retain(|name| name == typed || !self.is_apart(asked, name.as_str()));
        names
    }

    /// Whether the name is one of another form that isn't searched with the asked one.
    pub(crate) fn is_apart(&self, asked: &str, name: &str) -> bool {
        let pair = (key(asked), key(name));
        self.forms.state().apart.contains(&pair)
    }

    fn family(&self, bases: &[String]) -> Option<Arc<mychem::Molecules>> {
        let phrase = bases.join(" ");
        if let Some(page) = self.forms.state().molecules.get(&phrase) {
            return page.clone();
        }
        let (read, row) = self.asked(&mychem::SPEC, |leg| mychem::family(leg, bases));
        self.forms.keep(Source::Mychem, row);
        let read = read.map(Arc::new);
        self.forms.state().molecules.insert(phrase, read.clone());
        read
    }

    /// ChEMBL's names of the molecules that a name means, without trade names.
    pub(crate) fn molecule_names(&self, name: &str) -> Vec<String> {
        let found = self.named(name).unwrap_or_default();
        let names = found.iter().flat_map(mychem::Molecule::names);
        names.map(str::to_owned).collect()
    }

    /// ChEMBL's molecules that are named for this one: those that are one drug with it, and those
    /// that only one source links to it.
    pub(crate) fn named_forms(&self, name: &str) -> (Vec<String>, Vec<String>) {
        let read = |phrase: &str| self.molecules(phrase);
        let page = read(&first_word(name)).filter(|page| page.whole);
        let Some(page) = page.or_else(|| read(&name.to_lowercase())) else {
            return Default::default();
        };
        let forms = page.rows.iter().filter_map(|row| row.names().next());
        let forms = forms.filter(|own| DrugNameMatch::extends(own, name));
        let tied = forms.map(|own| (own.to_owned(), self.tie(own, name)));
        let tied = tied.filter(|(_, tie)| matches!(tie, Tie::Same(_) | Tie::Offered(_)));
        let (same, offered): (Vec<_>, Vec<_>) =
            tied.partition(|(_, tie)| matches!(tie, Tie::Same(_)));
        let names = |forms: Vec<(String, Tie)>| forms.into_iter().map(|(own, _)| own).collect();
        (names(same), names(offered))
    }

    fn tie(&self, form: &str, base: &str) -> Tie {
        if DrugNameMatch::same_identity(form, base) {
            return Tie::Same("ChEMBL");
        }
        let pair = (key(form), key(base));
        if let Some(tie) = self.forms.state().ties.get(&pair) {
            return *tie;
        }
        let tie = self.decide(form, base, &mut || self.nci_states(form, base));
        self.forms.state().ties.insert(pair, tie);
        tie
    }

    fn decide(&self, form: &str, base: &str, nci: &mut dyn FnMut() -> Option<bool>) -> Tie {
        let (Some(own), Some(of)) = (self.named(form), self.named(base)) else {
            return Tie::Unread;
        };
        if own.iter().any(|own| of.iter().any(|of| own.is(of))) {
            return Tie::Same("ChEMBL");
        }
        if own.is_empty() || of.is_empty() {
            return match nci() {
                None => Tie::Unread,
                Some(false) => Tie::None,
                Some(true) if !own.is_empty() && own.iter().all(|own| own.silent()) => {
                    Tie::Same("NCI")
                }
                Some(true) => Tie::Offered("Only NCI"),
            };
        }
        let mut best = Tie::None;
        for own in &own {
            for of in &of {
                let stated = own.states(of);
                let tie = if own.isotopes() != of.isotopes() {
                    if stated {
                        Tie::Offered("ChEMBL, with other isotopes,")
                    } else {
                        Tie::None
                    }
                } else if stated && own.holds(of) {
                    Tie::Same("ChEMBL")
                } else {
                    match (nci(), stated) {
                        (None, _) => Tie::Unread,
                        (Some(true), true) => Tie::Same("ChEMBL and NCI"),
                        (Some(true), false) if own.holds(of) || own.silent() => Tie::Same("NCI"),
                        (Some(true), false) => Tie::Offered("Only NCI"),
                        (Some(false), true) => Tie::Offered("Only ChEMBL"),
                        (Some(false), false) => Tie::None,
                    }
                };
                match tie {
                    Tie::Same(_) => return tie,
                    Tie::Unread => best = tie,
                    Tie::Offered(_) if best == Tie::None => best = tie,
                    Tie::Offered(_) | Tie::None => {}
                }
            }
        }
        best
    }

    /// ChEMBL's molecules of this name; `None` when they could not be read.
    fn named(&self, name: &str) -> Option<Vec<mychem::Molecule>> {
        let word = first_word(name);
        let page = self.molecules(&word)?;
        let found = page.named(name);
        if !found.is_empty() || page.whole || word == name.to_lowercase() {
            return Some(found);
        }
        let page = self.molecules(&name.to_lowercase())?;
        Some(page.named(name))
    }

    /// Read at once what deciding on several names takes: ChEMBL's molecules, and NCI's families
    /// of the names that ChEMBL doesn't settle.
    pub(crate) fn read_forms(&self, names: &[&str]) {
        let longer = |name: &&&str| name.split_whitespace().nth(1).is_some();
        let names: BTreeSet<_> = names.iter().filter(longer).copied().collect();
        let words: BTreeSet<_> = names.iter().map(|name| first_word(name)).collect();
        let words: Vec<_> = {
            let state = self.forms.state();
            let new = words
                .into_iter()
                .filter(|word| !state.molecules.contains_key(word));
            new.collect()
        };
        for words in words.chunks(ASKED).filter(|words| words.len() > 1) {
            let read = self.ask_mychem(words).map(Arc::new);
            // A page cut short leaves each word to its own read.
            if read.as_ref().is_none_or(|page| page.whole) {
                let mut state = self.forms.state();
                let pages = words.iter().map(|word| (word.clone(), read.clone()));
                state.molecules.extend(pages);
            }
        }
        let unsettled: Vec<_> = names
            .into_iter()
            .filter(|name| !self.forms.state().families.contains_key(&key(name)))
            .filter(|name| {
                let words: Vec<_> = name.split_whitespace().collect();
                let mut asks = false;
                let settled = (1..words.len()).any(|count| {
                    let base = words.get(..count).unwrap_or_default().join(" ");
                    let mut nci = || {
                        asks = true;
                        None
                    };
                    matches!(self.decide(name, &base, &mut nci), Tie::Same(_))
                });
                !settled && asks && self.named(name).is_some_and(|found| !found.is_empty())
            })
            .collect();
        if unsettled.len() > 1 {
            self.read_families(&unsettled);
        }
    }

    fn molecules(&self, phrase: &str) -> Option<Arc<mychem::Molecules>> {
        {
            let mut state = self.forms.state();
            state.used = true;
            if let Some(page) = state.molecules.get(phrase) {
                return page.clone();
            }
        }
        let read = self.ask_mychem(&[phrase.to_owned()]).map(Arc::new);
        let mut state = self.forms.state();
        state.molecules.insert(phrase.to_owned(), read.clone());
        read
    }

    fn ask_mychem(&self, phrases: &[String]) -> Option<mychem::Molecules> {
        if self.fetch.disabled(Source::Chembl) {
            self.forms.keep(Source::Chembl, disabled(Source::Chembl));
            return None;
        }
        let (read, row) = self.asked(&mychem::SPEC, |leg| mychem::molecules(leg, phrases));
        self.forms.keep(Source::Mychem, row);
        read
    }

    /// Whether NCI states both names as one drug; `None` when it could not be read.
    fn nci_states(&self, form: &str, base: &str) -> Option<bool> {
        let known = |name: &str| self.forms.state().families.get(&key(name)).cloned();
        let family = match known(form).or_else(|| known(base)) {
            Some(family) => family,
            None => self.read_families(&[form, base]),
        };
        family.map(|family| family.states(form, base))
    }

    /// Read NCI's families of these names in one request.
    pub(crate) fn read_families(&self, names: &[&str]) -> Option<Arc<ncit::Families>> {
        let keys: BTreeSet<_> = names.iter().map(|name| key(name)).collect();
        let (read, row) = self.asked(&ncit::SPEC, |leg| ncit::families(leg, &keys));
        self.forms.keep(Source::Ncit, row);
        let read = read.map(Arc::new);
        let mut state = self.forms.state();
        state.used = true;
        let drugs = read.iter().flat_map(|read| read.drugs()).map(key);
        for key in drugs.chain(keys).collect::<Vec<_>>() {
            state.families.insert(key, read.clone());
        }
        read
    }

    fn asked<T>(
        &self,
        spec: &'static biomcp_fetch::SourceSpec,
        read: impl FnOnce(&biomcp_fetch::Leg<'_>) -> Result<T, biomcp_fetch::RequestError>,
    ) -> (Option<T>, SourceOutcome) {
        let command = self.fetch.command_deadline(self.budget);
        let leg = self.fetch.leg(spec, command.deadline()).fresh(self.fresh);
        let result = read(&leg);
        let remaining = leg.command_remaining();
        let row = status::source(spec.source, leg.finish(), result.as_ref().err().copied());
        command.finish(remaining);
        (result.ok(), row)
    }
}

impl Forms {
    /// Take a source's row for a reply that words its own notice.
    pub(crate) fn take_row(&self, source: Source) -> Option<SourceOutcome> {
        self.state().sources.remove(&source)
    }
    /// Keep one row for a source, and the failed one of two.
    fn keep(&self, source: Source, mut row: SourceOutcome) {
        if let Some(reason) = row.reason
            && reason != Reason::Disabled
        {
            row.set_status(SourceStatus::Skipped(Some(reason)));
        }
        let mut state = self.state();
        if row.reason.is_some() || !state.sources.contains_key(&source) {
            state.sources.insert(source, row);
        }
    }
}

fn disabled(source: Source) -> SourceOutcome {
    let status = SourceStatus::Skipped(Some(Reason::Disabled));
    biomcp_adapters::registry::outcome(source, status)
}
