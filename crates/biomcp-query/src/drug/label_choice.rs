//! Choose one label when several share a drug name, by a written rule of facts the sources
//! state, and say which step chose it and how many labels match. BioMCP makes no clinical
//! choice here: no route, indication or product preference enters the rule.
use super::resolve::{Rank, within};
use crate::{Ctx, Outcome, status};
use biodata::{DrugId, Text};
use biomcp_adapters::openfda_label::{self as source, Record};
use biomcp_adapters::{drugsfda, purple_book};
use biomcp_fetch::{Deadline, Leg, RequestError};
use biomcp_types::{DrugGet, DrugHeader, DrugNameMatch, DrugSource, Source, SourceNotice, Status};
use std::cmp::Reverse;

/// The label rule a name get applies, stated in every label name lookup.
pub(super) const RANKING: &str = "own name: labels whose brand or generic name is the asked name \
     (an exact brand before generic names unless any label uses the name as its generic name; \
     brands that only begin with the name when no label carries it whole); then reference: the \
     Orange Book Reference Listed Drug (Drugs@FDA reference_drug) or the Purple Book reference \
     product, under its own brand rather than as an authorized generic when it has one; then the original packager's label before a repackager's copy; then the most \
     recent effective date; labels still tied make the reply partial and show in set ID order";

/// The rank tier of a label no source marks as a reference drug or product.
const NOT_REFERENCE: u8 = 1;
/// The rank tier of every label when the reference sources could not be read.
const UNCHECKED: u8 = 2;
/// The rank tier, before the reference step, of a label sold under its generic name, such as
/// an authorized generic of a reference application; the step turns it into `NOT_REFERENCE`.
const GENERIC_NAMED: u8 = 3;

/// The name rank of a label found only because its brand name begins with the name, as
/// WELLBUTRIN XL begins with Wellbutrin; used only when no label carries the name whole.
pub(super) const PREFIX: u8 = 2;

/// A label carrying the name whole, ranked by the label rule: the name match, then reference
/// (marked later by [`references`]), then original packager, then newest effective date, then
/// set ID, which orders a tie and decides nothing.
pub(super) fn candidate(
    matched: DrugNameMatch,
    row: &Record,
) -> Result<(Rank, DrugHeader), RequestError> {
    ranked(u8::from(matched != DrugNameMatch::Brand), row)
}

/// A label whose brand name only begins with the name, ranked by the same steps.
pub(super) fn prefix_candidate(row: &Record) -> Result<(Rank, DrugHeader), RequestError> {
    ranked(PREFIX, row)
}

fn ranked(name: u8, row: &Record) -> Result<(Rank, DrugHeader), RequestError> {
    let header = row.header()?;
    let effective = header.effective_date.map_or(0, |date| {
        u32::from(date.year()) * 10_000
            + u32::from(date.month().unwrap_or(0)) * 100
            + u32::from(date.day().unwrap_or(0))
    });
    let rank = (
        name,
        if row.own_brand() {
            NOT_REFERENCE
        } else {
            GENERIC_NAMED
        },
        u8::from(!row.original_packager()),
        Reverse(effective),
        header.id.to_string(),
    );
    Ok((rank, header))
}

/// When some matching label carries the name as its generic name, the name is a generic name,
/// so a label whose brand name repeats it (a generic maker filing as "Metformin") is no exact
/// brand match, and every label is ranked by the later steps alone.
pub(super) fn generic_name(candidates: &mut [(Rank, DrugHeader)]) {
    if candidates.iter().any(|((matched, ..), _)| *matched == 1) {
        for ((matched, ..), _) in candidates {
            *matched = 1;
        }
    }
}

/// Whether the labels were found by brand prefix, and the distinct brand names they carry.
pub(super) fn prefixed(candidates: &[(Rank, DrugHeader)]) -> Option<Vec<String>> {
    let ((matched, ..), _) = candidates.first()?;
    if *matched != PREFIX {
        return None;
    }
    let mut names: Vec<String> = Vec::new();
    for (_, header) in candidates {
        if let Some(name) = header.name.as_ref().map(|n| n.as_str().to_uppercase())
            && !names.contains(&name)
        {
            names.push(name);
        }
    }
    Some(names)
}

/// Mark the labels of the best name match whose application is a reference: a Drugs@FDA
/// application with a product its `reference_drug` marks (the Orange Book Reference Listed
/// Drug), or a BLA the bundled Purple Book names as a biosimilar's reference product. Then sort
/// by the whole rule. Only labels still tied on the name step are checked, and only when more
/// than one is.
fn references(
    cx: &Ctx<'_>,
    deadline: &Deadline<'_>,
    candidates: &mut [(Rank, DrugHeader)],
    discovery: &mut Outcome,
) {
    let Some(best) = candidates.iter().map(|((matched, ..), _)| *matched).min() else {
        return;
    };
    let named = |rank: &Rank| rank.0 == best;
    if candidates.iter().filter(|(rank, _)| named(rank)).count() > 1 {
        let mut fda: Vec<Text> = Vec::new();
        let mut blas: Vec<String> = Vec::new();
        for (_, header) in candidates.iter().filter(|(rank, _)| named(rank)) {
            for application in header.application_numbers.iter() {
                let number = application.as_str();
                if number.starts_with("BLA") {
                    if !blas.iter().any(|seen| seen == number) {
                        blas.push(number.to_owned());
                    }
                } else if (number.starts_with("NDA") || number.starts_with("ANDA"))
                    && !fda.contains(application)
                {
                    fda.push(application.clone());
                }
            }
        }
        // Sorted, so one set of labels always asks the same request.
        fda.sort_by(|a, b| a.as_str().cmp(b.as_str()));
        blas.sort();
        match designated(&within(cx, deadline.remaining()), &fda, &blas, discovery) {
            Ok(found) => {
                let reference = |header: &DrugHeader| {
                    header
                        .application_numbers
                        .iter()
                        .find(|number| found.iter().any(|f| f == number.as_str()))
                        .cloned()
                };
                // A reference application's labels under a brand of their own are its reference
                // labels; its authorized generics count only when it has no branded label.
                let branded: Vec<Text> = candidates
                    .iter()
                    .filter(|(rank, _)| named(rank) && rank.1 == NOT_REFERENCE)
                    .filter_map(|(_, header)| reference(header))
                    .collect();
                for (rank, header) in candidates.iter_mut() {
                    if named(rank)
                        && let Some(application) = reference(header)
                        && (rank.1 == NOT_REFERENCE || !branded.contains(&application))
                    {
                        rank.1 = 0;
                    }
                }
            }
            Err(why) => {
                disclose(
                    discovery,
                    format!("Could not check which labels are a reference drug or product: {why}."),
                );
                for (rank, _) in candidates.iter_mut().filter(|(rank, _)| named(rank)) {
                    rank.1 = UNCHECKED;
                }
            }
        }
    }
    unmark(candidates);
    candidates.sort_by(|a, b| a.0.cmp(&b.0));
}

/// Outside the reference step a label sold under its generic name ranks as any other label.
pub(super) fn unmark(candidates: &mut [(Rank, DrugHeader)]) {
    for (rank, _) in candidates.iter_mut() {
        if rank.1 == GENERIC_NAMED {
            rank.1 = NOT_REFERENCE;
        }
    }
}

/// The applications Drugs@FDA marks as a Reference Listed Drug and the BLAs the Purple Book
/// names as a reference product, or why they could not be read.
fn designated(
    cx: &Ctx<'_>,
    fda: &[Text],
    blas: &[String],
    discovery: &mut Outcome,
) -> Result<Vec<String>, String> {
    let mut found = Vec::new();
    if !fda.is_empty() {
        let command = cx.fetch.command_deadline(cx.budget);
        let leg = cx
            .fetch
            .leg(&drugsfda::SPEC, command.deadline())
            .fresh(cx.fresh);
        let read = drugsfda::reference_listed(&leg, fda);
        let remaining = leg.command_remaining();
        let attempt = status::source(Source::Drugsfda, leg.finish(), read.as_ref().err().copied());
        command.finish(remaining);
        if let Some(source) = discovery.sources.first_mut() {
            source.notices.extend(attempt.notices);
        }
        found.extend(read.map_err(|error| format!("Drugs@FDA: {error}"))?);
    }
    if !blas.is_empty() {
        let command = cx.fetch.command_deadline(cx.budget);
        let leg = cx.fetch.leg(&purple_book::SPEC, command.deadline());
        let names: Vec<&str> = blas.iter().map(String::as_str).collect();
        let read = purple_book::reference_products(&leg, &names);
        let remaining = leg.command_remaining();
        drop(leg.finish());
        command.finish(remaining);
        found.extend(read.map_err(|error| format!("Purple Book: {error}"))?);
    }
    Ok(found)
}

/// Mark the reply partial when labels tie on every step of the rule, or when the reference
/// step could not be read; the reason says which.
pub(super) fn settle(candidates: &[(Rank, DrugHeader)], out: &mut Outcome) {
    let unchecked = candidates
        .first()
        .is_some_and(|((_, reference, ..), _)| *reference == UNCHECKED);
    if tied(candidates) < 2 && !unchecked {
        return;
    }
    if out.status() == Status::Complete {
        status::item(out, true, false, true);
    }
    status::missing(
        out,
        biodata::text!("/result/identity/name_resolution/reason"),
        Source::OpenfdaLabel,
        None,
    );
}

/// How many labels share every step of the rule with the first.
fn tied(candidates: &[(Rank, DrugHeader)]) -> usize {
    let Some(((name, reference, copy, date, _), _)) = candidates.first() else {
        return 0;
    };
    candidates
        .iter()
        .take_while(|((n, r, c, d, _), _)| (n, r, c, d) == (name, reference, copy, date))
        .count()
}

/// Which label was chosen, how many labels match, and how each step of the rule narrowed
/// them; none when only one label matched.
pub(super) fn reason(candidates: &[(Rank, DrugHeader)]) -> Option<Box<str>> {
    let chosen = reason_among(candidates);
    let Some(names) = prefixed(candidates) else {
        return chosen;
    };
    let found = format!(
        "no label carries this name as a whole brand or generic name; {} {} a brand name that \
         begins with it: {}",
        candidates.len(),
        if candidates.len() == 1 {
            "label carries"
        } else {
            "labels carry"
        },
        named(&names)
    );
    Some(
        match chosen {
            Some(chosen) => format!("{found}; {chosen}"),
            None => found,
        }
        .into(),
    )
}

/// How many brand names a prefix match lists; a store brand or a word such as "Vicks" begins
/// hundreds of brand names, and the reply keeps its byte ceiling.
const NAMED: usize = 10;

/// The first brand names, and how many more there are.
fn named(names: &[String]) -> String {
    let listed = names
        .iter()
        .take(NAMED)
        .cloned()
        .collect::<Vec<_>>()
        .join(", ");
    match names.len().saturating_sub(NAMED) {
        0 => listed,
        more => format!("{listed}, and {more} more"),
    }
}

fn reason_among(candidates: &[(Rank, DrugHeader)]) -> Option<Box<str>> {
    let (((name, reference, copy, Reverse(date), _), chosen), others) =
        candidates.split_first()?;
    if others.is_empty() {
        return None;
    }
    let total = candidates.len();
    let count = |keep: &dyn Fn(&Rank) -> bool| candidates.iter().filter(|(r, _)| keep(r)).count();
    let own = count(&|r| r.0 == *name);
    let referenced = count(&|r| r.0 == *name && r.1 == *reference);
    let original = count(&|r| (r.0, r.1, r.2) == (*name, *reference, *copy));
    let newest = tied(candidates);
    let s = |n: usize| if n == 1 { "" } else { "s" };
    let mut steps = vec![if *name == PREFIX {
        format!("{own} of the {total} labels carry a brand name that begins with the asked name")
    } else {
        format!("{own} of the {total} labels carry the asked name as their own brand or generic name")
    }];
    if own > 1 {
        let kind = if chosen
            .application_numbers
            .iter()
            .any(|number| number.as_str().starts_with("BLA"))
        {
            "the BLA the Purple Book names as the reference product"
        } else {
            "an application Drugs@FDA marks as the Orange Book Reference Listed Drug"
        };
        steps.push(match *reference {
            0 => format!(
                "{referenced} of those {} {kind}",
                if referenced == 1 { "carries" } else { "carry" }
            ),
            UNCHECKED => "which of those is a reference drug or product could not be read, so none was preferred".into(),
            _ => "none of those is marked a Reference Listed Drug in Drugs@FDA or a reference product in the Purple Book".into(),
        });
    }
    if referenced > 1 {
        steps.push(if *copy == 0 {
            format!("{original} of those {} from the original packager", if original == 1 { "is" } else { "are" })
        } else {
            "all of those are repackaged copies".into()
        });
    }
    if original > 1 {
        let date = if *date == 0 {
            "no effective date".to_owned()
        } else {
            format!("{}-{:02}-{:02}", date / 10_000, date / 100 % 100, date % 100)
        };
        steps.push(if newest == 1 {
            format!("it has the most recent effective date, {date}")
        } else {
            format!(
                "{newest} share the most recent effective date, {date}, so they tie and the first by set ID is shown"
            )
        });
    }
    Some(
        format!(
            "chose {} ({}): {}; {} other label{} share{} this name",
            chosen.name.as_ref().map_or("", |n| n.as_str()),
            chosen.id,
            steps.join("; "),
            others.len(),
            s(others.len()),
            if others.len() == 1 { "s" } else { "" },
        )
        .into(),
    )
}

/// Apply the reference step, then recover a holder's label for a brand found only on
/// repackaged copies; returns the recovered label's reads.
pub(super) fn choose(
    cx: &Ctx<'_>,
    deadline: &Deadline<'_>,
    queries: &[DrugGet],
    candidates: &mut Vec<(Rank, DrugHeader)>,
    discovery: &mut Outcome,
) -> Option<Vec<Outcome>> {
    references(cx, deadline, candidates, discovery);
    recover(cx, deadline, queries, candidates, discovery)
}

/// A brand found only on repackager copies can use the original packager's label from the
/// same application. Multiple possible applications give no basis for recovering one holder.
fn recover(
    cx: &Ctx<'_>,
    deadline: &Deadline<'_>,
    queries: &[DrugGet],
    candidates: &mut Vec<(Rank, DrugHeader)>,
    discovery: &mut Outcome,
) -> Option<Vec<Outcome>> {
    let application = repackaged_application(candidates).cloned()?;
    let mut holders = find_holders(&within(cx, deadline.remaining()), &application, discovery);
    // The holder's labels share the copies' one application, so its reference step too.
    let reference = candidates.first().map_or(NOT_REFERENCE, |(rank, _)| rank.1);
    for (rank, _) in &mut holders {
        rank.1 = reference;
    }
    holders.sort_by(|a, b| a.0.cmp(&b.0));
    let read = holders.first().and_then(|(_, holder)| {
        crate::next::checked(
            super::selected_as(&within(cx, deadline.remaining()), queries, &holder.id, true),
            DrugSource::OpenfdaLabel.source(),
            &mut discovery.problems,
        )
    });
    if let Some(read) = read.filter(|parts| {
        parts
            .iter()
            .all(|out| super::label_application::verified_label(out, application.as_str()))
    }) {
        holders.append(candidates);
        *candidates = holders;
        disclose(
            discovery,
            format!(
                "The brand search found repackaged copies; checked application {application} for the original packager's label."
            ),
        );
        return Some(read);
    }
    disclose(
        discovery,
        format!(
            "The holder label for {application} could not be read. The fallback label is a repackager's copy."
        ),
    );
    disclose(
        discovery,
        format!(
            "For FDA approval documents, use get drug {application} approvals --source drugsfda."
        ),
    );
    None
}

fn find_holders(
    cx: &Ctx<'_>,
    application: &Text,
    discovery: &mut Outcome,
) -> Vec<(Rank, DrugHeader)> {
    let command = cx.fetch.command_deadline(cx.budget);
    let leg = cx
        .fetch
        .leg(&source::SPEC, command.deadline())
        .fresh(cx.fresh);
    let found = original_packagers(&leg, application, &mut discovery.problems);
    let remaining = leg.command_remaining();
    let error = found.as_ref().err().copied();
    let attempt = status::source(DrugSource::OpenfdaLabel.source(), leg.finish(), error);
    command.finish(remaining);
    if let Some(source) = discovery.sources.first_mut() {
        source.notices.extend(attempt.notices);
    }
    match found {
        Ok(found) => found,
        Err(error) => {
            disclose(
                discovery,
                format!(
                    "Could not check application {application} for the original packager: {error}."
                ),
            );
            Vec::new()
        }
    }
}

fn disclose(discovery: &mut Outcome, message: String) {
    if let Some(source) = discovery.sources.first_mut() {
        source.notices.push(SourceNotice::RequestGuidance {
            data_date: None,
            message: message.into(),
            retry_after_seconds: None,
        });
    }
}

fn repackaged_application(candidates: &[(Rank, DrugHeader)]) -> Option<&Text> {
    let [application] = candidates.first()?.1.application_numbers.as_ref() else {
        return None;
    };
    if !application
        .as_str()
        .parse::<DrugId>()
        .is_ok_and(|id| DrugSource::Drugsfda.accepts(&id))
    {
        return None;
    }
    candidates
        .iter()
        .all(|((matched, _, copy, ..), header)| {
            (*matched, *copy) == (0, 1)
                && header.application_numbers.as_ref() == std::slice::from_ref(application)
        })
        .then_some(application)
}

fn original_packagers(
    leg: &Leg<'_>,
    application: &Text,
    problems: &mut Vec<biomcp_types::Problem>,
) -> Result<Vec<(Rank, DrugHeader)>, RequestError> {
    let mut offset = 0;
    let mut originals = Vec::new();
    loop {
        let page = source::search(leg, application, 50, offset).page?;
        problems.extend(page.problems);
        for row in &page.window.rows {
            if row.original_packager() {
                let (rank, header) = candidate(DrugNameMatch::Brand, row)?;
                if header.application_numbers.contains(application) {
                    // The input matched the brand on the copies; the application links the
                    // original, whose own published name may be generic.
                    originals.push((rank, header));
                }
            }
        }
        let Some(next) = page.window.next_offset() else {
            return Ok(originals);
        };
        offset = next;
    }
}
