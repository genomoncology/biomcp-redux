//! Recover only exact, application-linked originator labels from a text search.
use super::SOURCE;
use crate::drug::{resolve::within, selected_as};
use crate::{Ctx, Outcome, status};
use biodata::{DrugId, Text};
use biomcp_adapters::openfda_label::{self as source, LabelHolder, dailymed};
use biomcp_types::{
    DrugGet, DrugHeader, DrugNameMatch, DrugSource, ReplyData, SourceState, Status,
};

const CANDIDATES: u32 = 50;

pub(in crate::drug) fn recover(
    cx: &Ctx<'_>,
    queries: &[DrugGet],
    name: &Text,
    application: Option<&str>,
) -> Option<Vec<Outcome>> {
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    let leg = cx.fetch.leg(&source::SPEC, deadline).fresh(cx.fresh);
    let page = source::search_text(&leg, name, CANDIDATES).ok()?;
    let report = status::source(SOURCE, leg.finish(), None);
    if report.state != SourceState::Ok || page.window.total()? != page.window.rows.len() as u64 {
        return None;
    }
    let mut matches = page.window.rows.iter().filter_map(|record| {
        let choice = record.choice();
        let header = record.header().ok()?;
        (choice.original
            && choice.holder == LabelHolder::Brand
            && record.exact_name_match(name) == Some(DrugNameMatch::Brand)
            && header_matches(&header, name, application))
        .then_some(header)
    });
    let mut matches = matches.peekable();
    matches.peek()?;
    let leg = cx.fetch.leg(&dailymed::SPEC, deadline).fresh(cx.fresh);
    let current = dailymed::current(&leg, name).ok()?;
    let listed = status::source(SOURCE, leg.finish(), None);
    let budget = deadline.remaining();
    command.finish(budget);
    if listed.state != SourceState::Ok {
        return None;
    }
    let mut matches = matches.filter(|label| {
        current
            .iter()
            .any(|row| row.matches(&label.id, label.version.as_ref()))
    });
    let chosen = matches.next()?;
    if matches.any(|other| chosen.id != other.id) {
        return None;
    }
    let mut parts = selected_as(&within(cx, budget), queries, &chosen.id).ok()?;
    for part in &mut parts {
        let header = identity(part)?;
        if header.version != chosen.version
            || header.application_numbers != chosen.application_numbers
            || !header_matches(header, name, application)
            || !matches!(part.status(), Status::Complete | Status::Absent)
        {
            return None;
        }
        if let Some(label) = part.sources.iter_mut().find(|row| row.source == SOURCE) {
            label.guide("Recovered through label text. openFDA identifies the original packager, brand and application. DailyMed lists this set and version as current.");
        }
        part.problems.extend(page.problems.iter().cloned());
    }
    Some(parts)
}

fn header_matches(header: &DrugHeader, name: &Text, application: Option<&str>) -> bool {
    header
        .name
        .as_ref()
        .is_some_and(|brand| DrugNameMatch::same_identity(brand.as_str(), name.as_str()))
        && !header.application_numbers.is_empty()
        && application.is_none_or(|id| {
            header
                .application_numbers
                .iter()
                .any(|number| number.as_str() == id)
        })
}

pub(in crate::drug) fn unverified_set(query: &DrugGet, out: &mut Outcome) {
    if query.source() != DrugSource::OpenfdaLabel || query.is_name() || query.is_label_application()
    {
        return;
    }
    if identity(out).is_some()
        && let Some(label) = out.sources.iter_mut().find(|row| row.source == SOURCE)
    {
        label.guide("This set ID is not verified as current. Use a brand or application lookup to check for current prescribing information.");
    }
}

fn identity(out: &Outcome) -> Option<&DrugHeader> {
    match &out.body {
        ReplyData::DrugLabel {
            body: Some(body), ..
        } => Some(&body.identity),
        ReplyData::DrugCard {
            body: Some(body), ..
        } => Some(&body.header),
        _ => None,
    }
}
