//! A typed salt or brand opens its own MyChem record (1762). MyChem files a salt's products and
//! names under the base molecule's record, which so scores higher for the salt's name: `edetate
//! calcium disodium` opened edetic acid, and the reply listed edetate disodium, another drug.
//! This is the last step of a `get drug` a caller typed. Name lookups for searches and for the
//! sections of other sources keep the base's record, whose names find more.
use super::resolve::{self, header_mut, header_name_resolution, lookup_deadline, within};
use crate::{Ctx, Outcome, next, status};
use biodata::{DrugId, Text};
use biomcp_adapters::mychem::{self, NameHit};
use biomcp_types::{
    DrugGet, DrugHeader, DrugNameMatch, DrugSource, ReplyData, Request, Source, SourceOutcome,
    Status, StepKind,
};

const RANKING: &str = "the record whose own main name is the typed name, or the ingredient FDA \
                       states for the typed brand, before one that only lists the name";

/// MyChem files names of several salts under the base, and no field of its record says which
/// name is which salt's: edetic acid lists edetate disodium beside edetate calcium disodium.
const OTHER_FORM: &str = "name can belong to another form, which can be another drug.";

/// What a name's search saw of the record that carries the name as its own main name.
#[derive(Clone, Debug)]
pub(crate) enum Own {
    /// The opened record carries it.
    Opened,
    /// Another record does.
    Record(DrugId),
    /// None that was read does.
    Missing {
        /// The name is a salt's or an ester's.
        form: bool,
        /// Later matches were not read.
        unread: bool,
    },
}

/// The name asked last, with what its search saw, and what FDA states for the typed brand.
#[derive(Clone, Debug, Default)]
pub(crate) struct Seen {
    asked: Option<(Text, Own)>,
    /// What MyChem names the records that matched, by ID.
    names: std::collections::BTreeMap<Box<str>, Text>,
    stated: Option<String>,
    sources: Vec<SourceOutcome>,
}

impl Seen {
    pub(in crate::drug) fn looked(
        &mut self,
        name: &Text,
        own: Own,
        matched: &[(resolve::Rank, DrugHeader)],
    ) {
        self.asked = Some((name.clone(), own));
        self.names = matched
            .iter()
            .filter_map(|(_, header)| Some((header.id.to_string().into(), header.name.clone()?)))
            .collect();
    }
    /// The one active ingredient FDA states for the typed brand, and the reads that say so.
    pub(in crate::drug) fn states(&mut self, ingredient: String, sources: &[SourceOutcome]) {
        self.stated = Some(ingredient);
        self.sources = sources.to_vec();
    }
    fn of(&self, name: &str) -> Option<&Own> {
        self.asked
            .as_ref()
            .filter(|(asked, _)| DrugNameMatch::same_identity(asked.as_str(), name))
            .map(|(_, own)| own)
    }
}

/// The record a name has of its own.
enum Found {
    Opened,
    Record(DrugId),
    Missing,
    Failed,
}

/// Open the typed name's own record in place of the base's in every part of the reply.
pub(crate) fn open(cx: &Ctx<'_>, parts: &[DrugGet], outs: &mut [Outcome]) {
    let Some(query) = parts
        .first()
        .filter(|query| query.source() == DrugSource::Mychem && query.is_name())
    else {
        return;
    };
    let typed = query.input().as_str();
    let Some(first) = outs.first_mut().filter(|_| parts.len() == outs.len()) else {
        return;
    };
    let settles = matches!(first.drug_own.of(typed), Some(Own::Record(_)));
    if !(first.status() == Status::Complete || first.status() == Status::Partial && settles) {
        return;
    }
    let official = official(first, typed);
    let seen = first.drug_own.clone();
    let Some(opened) = header_mut(&mut first.body)
        .filter(|header| header.source() == DrugSource::Mychem)
        .map(|header| header.clone())
    else {
        return;
    };
    let base = opened
        .name
        .as_ref()
        .map_or_else(|| opened.id.to_string(), Text::to_string);
    let deadline = lookup_deadline(cx);
    let left = || within(cx, deadline.remaining());
    let (wanted, found, sources) = match seen.of(typed) {
        Some(Own::Opened) => return,
        Some(Own::Record(id)) => (typed.to_owned(), Found::Record(id.clone()), Vec::new()),
        asked => {
            let (form, unread) = match asked {
                Some(Own::Missing { form, unread }) => (*form, *unread),
                _ => (false, false),
            };
            let own = if unread {
                find(&left(), typed, &opened.id)
            } else {
                Found::Missing
            };
            if !matches!(own, Found::Missing) || form {
                (typed.to_owned(), own, Vec::new())
            } else if official {
                return;
            } else if let Some((stated, sources)) = stated(&left(), query.input(), &seen, outs) {
                let own = match seen.of(&stated) {
                    Some(Own::Opened) => Found::Opened,
                    Some(Own::Record(id)) => Found::Record(id.clone()),
                    _ if DrugNameMatch::same_identity(&stated, &base) => Found::Opened,
                    _ => find(&left(), &stated, &opened.id),
                };
                (stated, own, sources)
            } else {
                return;
            }
        }
    };
    let form = if DrugNameMatch::same_identity(&wanted, typed) {
        String::new()
    } else {
        format!("FDA gives {typed} one active ingredient, {wanted}. ")
    };
    let id = match found {
        Found::Opened => return,
        Found::Record(id) => id,
        Found::Missing => {
            let reason = format!(
                "{form}MyChem holds no record named {wanted}; this is the record of {base}. A listed \
                 {OTHER_FORM}"
            );
            outs.iter_mut().for_each(|out| say(out, &reason));
            return;
        }
        Found::Failed => {
            let reason = format!(
                "{form}Whether MyChem holds a record named {wanted} could not be read; this is \
                 the record of {base}. A listed {OTHER_FORM}"
            );
            outs.iter_mut().for_each(|out| {
                say(out, &reason);
                resolve::unsettled_reason(out);
            });
            return;
        }
    };
    let read = super::selected_as(&left(), parts, &id, true).unwrap_or_default();
    let opens = |out: &Outcome| matches!(out.status(), Status::Complete | Status::Partial);
    if read.len() != outs.len() || !read.iter().all(opens) {
        let reason = format!(
            "{form}MyChem's own record of {wanted}, {id}, could not be read; this is the record \
             of {base}. A listed {OTHER_FORM}"
        );
        outs.iter_mut().for_each(|out| {
            say(out, &reason);
            resolve::unsettled_reason(out);
        });
        return;
    }
    let reason = format!(
        "{form}This is MyChem's own record of {}. The first next call opens {base}. In both, a \
         {OTHER_FORM}",
        if form.is_empty() {
            wanted.as_str()
        } else {
            "it"
        }
    );
    for ((out, mut own), part) in outs.iter_mut().zip(read).zip(parts) {
        replace(cx, part, (&opened.id, &id), out, &mut own, &reason);
        for source in &sources {
            if !own.sources.iter().any(|row| row.source == source.source) {
                own.sources.push(source.clone());
            }
        }
        *out = own;
    }
}

/// Whether the card's sources type the name as an official one of this drug, or as its code.
fn official(out: &Outcome, typed: &str) -> bool {
    matches!(&out.body, ReplyData::DrugCard { body: Some(card), .. }
        if card.official_names.iter().chain(card.code_names.iter())
            .any(|name| DrugNameMatch::same_identity(name.as_str(), typed)))
}

/// The one ingredient FDA states for the typed brand. The gate has asked FDA's directory for a
/// name that a record states as a brand; a name that a record states only as a synonym, as
/// Calcium Disodium Versenate, is asked of Drugs@FDA's approved brands here.
fn stated(
    cx: &Ctx<'_>,
    typed: &Text,
    seen: &Seen,
    outs: &mut [Outcome],
) -> Option<(String, Vec<SourceOutcome>)> {
    if let Some(stated) = &seen.stated {
        return Some((stated.clone(), seen.sources.clone()));
    }
    if cx.fetch.disabled(Source::Drugsfda) {
        return None;
    }
    let (parts, row) = resolve::brand(cx, typed);
    if status::lookup_unread(&row) {
        let reason = format!(
            "Which ingredient FDA states for {typed} could not be read, so this record may be \
             its base's."
        );
        for out in outs {
            out.sources.push(row.clone());
            say(out, &reason);
            resolve::unsettled_reason(out);
        }
        return None;
    }
    match parts?.as_slice() {
        [only] => Some((only.to_lowercase(), vec![row])),
        _ => None,
    }
}

/// Ask MyChem for the record whose own main name this is. FDA's own name for a substance comes
/// first, then the record with the most identifiers. A record that differs from the opened one
/// only in stereo or charge is the same drug, and the search's score has decided between them.
fn find(cx: &Ctx<'_>, name: &str, opened: &DrugId) -> Found {
    let command = cx.fetch.command_deadline(cx.budget);
    let leg = cx
        .fetch
        .leg(&mychem::SPEC, command.deadline())
        .fresh(cx.fresh);
    let read = mychem::main_named(&leg, name, super::search_names::NAME_ROWS);
    let remaining = leg.command_remaining();
    leg.finish();
    command.finish(remaining);
    let Ok(read) = read else {
        return Found::Failed;
    };
    if read.value.iter().any(|hit| hit.is_molecule(opened)) {
        return Found::Opened;
    }
    read.value
        .iter()
        .rev()
        .max_by_key(|hit: &&NameHit| (hit.named_by_fda(), hit.identifiers()))
        .map_or(Found::Missing, |hit| Found::Record(hit.header.id.clone()))
}

/// Add a sentence to why the record opened.
fn say(out: &mut Outcome, reason: &str) {
    if let Some(resolution) = header_name_resolution(out) {
        resolution.reason = Some(match resolution.reason.take() {
            Some(earlier) => format!("{earlier} {reason}").into(),
            None => reason.into(),
        });
    }
}

/// Carry the typed name, the reads and the other choices over, and offer the base's record first.
fn replace(
    cx: &Ctx<'_>,
    part: &DrugGet,
    (base, id): (&DrugId, &DrugId),
    old: &mut Outcome,
    own: &mut Outcome,
    reason: &str,
) {
    let other = next::checked(
        part.with_native_id(base.clone()),
        Source::Mychem,
        &mut own.problems,
    )
    .map(|get| {
        next::Step::run(
            StepKind::Disambiguate,
            &[Source::Mychem],
            Request::GetDrug(get),
            cx.fresh,
        )
    });
    if let Some(mut resolution) = header_mut(&mut old.body).and_then(|h| h.name_resolution.take())
        && let Some(header) = header_mut(&mut own.body)
    {
        let opens = |step: &biomcp_types::Step, id: &DrugId| {
            step.args
                .get(2)
                .is_some_and(|arg| arg.to_string() == id.to_string())
        };
        let mut alternatives = vec![biomcp_types::Step {
            kind: StepKind::Disambiguate,
            args: vec![
                "get".into(),
                "drug".into(),
                base.to_string().into(),
                "--source".into(),
                "mychem".into(),
            ]
            .into(),
            options: Default::default(),
        }];
        alternatives.extend(
            resolution
                .alternatives
                .iter()
                .filter(|step| !opens(step, id) && !opens(step, base))
                .take(4)
                .cloned(),
        );
        resolution.alternative_names = alternatives
            .iter()
            .filter_map(|step| old.drug_own.names.get_key_value(step.args.get(2)?))
            .map(|(id, name)| (id.clone(), name.clone()))
            .collect();
        resolution.total = resolution.total.max(alternatives.len() as u64 + 1);
        resolution.alternatives = alternatives.into();
        resolution.ranking = RANKING.into();
        resolution.reason = Some(reason.into());
        header.name_resolution = Some(resolution);
    }
    let offered = std::mem::take(&mut old.next)
        .into_iter()
        .filter(|step| step.0 == StepKind::Disambiguate);
    own.next.extend(offered);
    own.next.splice(..0, other);
    // The base record's own rejected fields are not this record's.
    old.problems.clear();
    resolve::carry(old, own);
    status::item(own, true, false, own.status() == Status::Partial);
}
