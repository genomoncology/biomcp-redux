//! Recover only exact, application-linked originator labels from a text search.
use super::SOURCE;
use crate::drug::{resolve::within, selected_as};
use crate::{Ctx, Outcome, status};
use biodata::Text;
use biomcp_adapters::dailymed;
use biomcp_adapters::openfda_label::{self as source, LabelHolder};
use biomcp_fetch::RequestError;
use biomcp_types::{
    DrugGet, DrugHeader, DrugNameMatch, DrugSource, ReplyData, SourceState, Status,
};

const CANDIDATES: u32 = 50;

pub(in crate::drug) fn recover(
    cx: &Ctx<'_>,
    queries: &[DrugGet],
    name: &Text,
    application: Option<&str>,
    discovery: &mut Outcome,
) -> Option<Vec<Outcome>> {
    match recover_current(cx, queries, name, application) {
        Ok(found) => found,
        Err(error) => {
            disclose_failure(discovery, error);
            None
        }
    }
}

pub(in crate::drug) fn disclose_failure(out: &mut Outcome, error: RequestError) {
    // Older recordings have no exchange for this optional second lookup.
    if status::reason(error) != Some(biomcp_types::Reason::ReplayMiss)
        && let Some(source) = out.sources.iter_mut().find(|row| row.source == SOURCE)
    {
        source.guide(format!(
            "Could not verify a current label after the index miss ({error})."
        ));
    }
}

fn recover_current(
    cx: &Ctx<'_>,
    queries: &[DrugGet],
    name: &Text,
    application: Option<&str>,
) -> Result<Option<Vec<Outcome>>, RequestError> {
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    let leg = cx.fetch.leg(&source::SPEC, deadline).fresh(cx.fresh);
    let page = source::search_text(&leg, name, CANDIDATES)?;
    let report = status::source(SOURCE, leg.finish(), None);
    if report.state != SourceState::Ok || page.window.total() != Some(page.window.rows.len() as u64)
    {
        return Ok(None);
    }
    let mut matches = Vec::new();
    for record in &page.window.rows {
        let choice = record.choice();
        if choice.original
            && choice.holder == LabelHolder::Brand
            && record.exact_name_match(name) == Some(DrugNameMatch::Brand)
        {
            let header = record.header()?;
            if header_matches(&header, name, application) {
                matches.push(header);
            }
        }
    }
    if matches.is_empty() {
        return Ok(None);
    }
    let leg = cx.fetch.leg(&dailymed::SPEC, deadline).fresh(cx.fresh);
    let current = dailymed::current(&leg, name)?;
    let listed = status::source(SOURCE, leg.finish(), None);
    let budget = deadline.remaining();
    command.finish(budget);
    if listed.state != SourceState::Ok {
        return Ok(None);
    }
    matches.retain(|label| {
        current
            .iter()
            .any(|row| row.matches(&label.id, label.version.as_ref()))
    });
    let Some(chosen) = matches.first() else {
        return Ok(None);
    };
    if matches.iter().any(|other| chosen.id != other.id) {
        return Ok(None);
    }
    read_match(&within(cx, budget), queries, name, chosen, page.problems)
}

fn read_match(
    cx: &Ctx<'_>,
    queries: &[DrugGet],
    name: &Text,
    chosen: &DrugHeader,
    problems: Vec<biomcp_types::Problem>,
) -> Result<Option<Vec<Outcome>>, RequestError> {
    let mut parts =
        selected_as(cx, queries, &chosen.id).map_err(|_| biomcp_fetch::bad_reply(SOURCE, None))?;
    for part in &mut parts {
        let Some(header) = identity(part) else {
            return Ok(None);
        };
        if header.version != chosen.version
            || header.application_numbers != chosen.application_numbers
            || !header_matches(header, name, None)
            || !matches!(part.status(), Status::Complete | Status::Absent)
        {
            return Ok(None);
        }
        if let Some(label) = part.sources.iter_mut().find(|row| row.source == SOURCE) {
            label.guide(
                "Recovered through label text. openFDA confirms the original packager, brand and application. \
                 DailyMed lists this set and version as current.",
            );
        }
        part.problems.extend(problems.iter().cloned());
    }
    Ok(Some(parts))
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
