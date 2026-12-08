//! One drug-name resolver (1420): a typed name means the record `get drug` opens for it, and a
//! search widens with that record's names, whichever of the drug's names was typed. One
//! phrase request finds the structure that states the name; only a name that several
//! structures state, or that too many rows state to read at once, needs get drug's ranking.
//! A salt or ester form resolves to its base molecule, so a brand that names the salt, such as
//! Plavix for clopidogrel bisulfate, searches the molecule's names. The phrase request is read
//! once: when the record is not settled, its own names answer, as before 1420.
use super::search_names::{Found, NAME_ROWS, phrase_found, with_other_names};
use crate::{Ctx, Outcome};
use biodata::Text;
use biomcp_types::{DrugGet, DrugSource, Reason, ReplyData, Status};

/// The record for the typed name and its names, and whether the record lookup ran out of time,
/// so the names are the phrase request's guess.
pub(super) fn record(cx: &Ctx<'_>, input: &Text, out: &mut Outcome) -> (Found, bool) {
    let read = phrase_read(cx, input);
    let (asked, one) = match structure(&read) {
        Stated::One(key) => (key, true),
        Stated::Several => (input.clone(), false),
        // A name no row states, or a request that failed, is answered by the phrase read.
        Stated::None => return (phrase_found(cx, read), false),
    };
    match settle(cx, &asked, input, out, true) {
        // One structure: its rows' names join the record's, so a brand or code another row of
        // the same structure states, such as Ozempic for semaglutide, is still searched.
        Settled::Names(found) if one => (joined(found, phrase_found(cx, read)), false),
        Settled::Names(found) => (found, false),
        Settled::Open { timed_out } => (phrase_found(cx, read), timed_out),
    }
}

/// The record's names, then each name the phrase read's rows add.
fn joined(record: Found, rows: Found) -> Found {
    match (record, rows) {
        (
            Found::Names {
                mut names,
                preferred,
                mut official,
                record,
                evidence,
                problems,
            },
            Found::Names {
                names: more,
                official: more_official,
                ..
            },
        ) => {
            for name in more {
                if !names
                    .iter()
                    .any(|known| biomcp_types::same_spelling(known.as_str(), name.as_str()))
                {
                    names.push(name);
                }
            }
            for name in more_official {
                if !official
                    .iter()
                    .any(|known| known.eq_ignore_ascii_case(&name))
                {
                    official.push(name);
                }
            }
            Found::Names {
                names,
                preferred,
                official,
                record,
                evidence,
                problems,
            }
        }
        (record, _) => record,
    }
}

/// What the get-drug read settled.
enum Settled {
    /// The record's names.
    Names(Found),
    /// No settled record; whether the read ran out of time.
    Open { timed_out: bool },
}

fn settle(cx: &Ctx<'_>, asked: &Text, input: &Text, out: &mut Outcome, salt: bool) -> Settled {
    let Some(query) = crate::next::checked(
        DrugGet::named(asked.clone(), DrugSource::Mychem),
        DrugSource::Mychem.source(),
        &mut out.problems,
    ) else {
        return Settled::Open { timed_out: false };
    };
    let found = super::aliases::get(cx, &query);
    let timed_out = found
        .sources
        .iter()
        .any(|row| row.reason == Some(Reason::DeadlineExceeded));
    let ReplyData::DrugCard {
        body: Some(card), ..
    } = &found.body
    else {
        return Settled::Open { timed_out };
    };
    if found.status() != Status::Complete {
        // A record get drug could not settle is left to the phrase read, which says when the
        // name fits several drugs.
        return Settled::Open { timed_out };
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
    if salt && let Some(base) = base {
        let asked = match structure(&phrase_read(cx, &base)) {
            Stated::One(key) => Some(key),
            Stated::Several => Some(base),
            Stated::None => None,
        };
        if let Some(asked) = asked
            && let based @ Settled::Names(_) = settle(cx, &asked, input, out, false)
        {
            return based;
        }
    }
    let preferred = names
        .first()
        .map(|name| name.to_string())
        .into_iter()
        .collect();
    let names = names.into_iter().cloned().collect();
    let official = card.official_names.iter().map(Text::to_string).collect();
    let record = card.header.id.to_string();
    let found = with_other_names(
        (names, preferred, official),
        input,
        record,
        found.sources,
        found.problems,
    );
    if matches!(found, Found::Names { .. }) {
        Settled::Names(found)
    } else {
        Settled::Open { timed_out: false }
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
    /// Several structures state it, or more rows than one page, so get drug's ranking decides.
    Several,
    /// No row states it, or the request failed.
    None,
}

fn structure(read: &PhraseRead) -> Stated {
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
            .filter(|row| row.structure.is_some())
    };
    let structures: std::collections::BTreeSet<_> =
        rows().filter_map(|row| row.structure.as_deref()).collect();
    match (structures.len(), rows().next()) {
        (0, _) | (_, None) => Stated::None,
        (1, Some(row)) => Text::new(&row.id).map_or(Stated::None, Stated::One),
        _ => Stated::Several,
    }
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
