//! One drug-name resolver (1420): a typed name means the record `get drug` opens for it, and a
//! search widens with that record's names, whichever of the drug's names was typed. One
//! phrase request finds the structure that states the name; only a name that several
//! structures state, or that too many rows state to read at once, needs get drug's ranking.
//! A salt or ester form resolves to its base molecule, so a brand that names the salt, such as
//! Plavix for clopidogrel bisulfate, searches the molecule's names.
use super::search_names::{Found, NAME_ROWS, failure, with_other_names};
use crate::{Ctx, Outcome};
use biodata::Text;
use biomcp_types::{DrugGet, DrugSource, ReplyData, Status};

/// The record for the typed name and its names; a name get drug does not settle gives
/// `Found::Nothing`, so the phrase lookup answers as before.
pub(super) fn record(cx: &Ctx<'_>, input: &Text, out: &mut Outcome) -> Found {
    record_as(cx, input, input, out, true)
}

fn record_as(cx: &Ctx<'_>, name: &Text, input: &Text, out: &mut Outcome, salt: bool) -> Found {
    let asked = match structure(cx, name) {
        Stated::One(key) => key,
        Stated::Several => name.clone(),
        // A name no row states, or a lookup that failed, is left to the phrase lookup, which
        // says which it was.
        Stated::None => return Found::Nothing,
    };
    let Some(query) = crate::next::checked(
        DrugGet::named(asked, DrugSource::Mychem),
        DrugSource::Mychem.source(),
        &mut out.problems,
    ) else {
        return Found::Nothing;
    };
    let found = super::aliases::get(cx, &query);
    let ReplyData::DrugCard {
        body: Some(card), ..
    } = &found.body
    else {
        if found.status() == Status::Failed {
            return failure(found.local, found.sources);
        }
        return Found::Nothing;
    };
    if found.status() != Status::Complete {
        // A record get drug could not settle passes to the phrase lookup, which says when the
        // name fits several drugs.
        return Found::Nothing;
    }
    let names = super::aliases::names(card);
    // A record of a salt form names it so in its own name or its first-ranked names, as
    // Coumadin's record does with "Warfarin sodium".
    let base = card
        .header
        .name
        .iter()
        .chain(card.official_names.iter())
        .chain(names.iter().copied())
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
        && let based @ Found::Names { .. } = record_as(cx, &base, input, out, false)
    {
        return based;
    }
    let preferred = names
        .first()
        .map(|name| name.to_string())
        .into_iter()
        .collect();
    let names = names.into_iter().cloned().collect();
    let official = card.official_names.iter().map(Text::to_string).collect();
    let record = card.header.id.to_string();
    with_other_names(
        (names, preferred, official),
        input,
        record,
        found.sources,
        found.problems,
    )
}

/// The base molecule's name of a record named as a salt or ester form.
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

/// The structures whose rows state the name, from one phrase request.
fn structure(cx: &Ctx<'_>, name: &Text) -> Stated {
    let command = cx.fetch.command_deadline(cx.budget);
    let leg = cx
        .fetch
        .leg(&biomcp_adapters::mychem::SPEC, command.deadline())
        .fresh(cx.fresh);
    let result = biomcp_adapters::mychem::name_records(&leg, name.as_str(), NAME_ROWS);
    let remaining = leg.command_remaining();
    let _report = leg.finish();
    command.finish(remaining);
    let Ok(page) = result else {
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
