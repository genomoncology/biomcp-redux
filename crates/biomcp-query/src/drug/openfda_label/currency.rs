//! Report current-set membership independently of the version openFDA supplies.
use super::SOURCE;
use crate::{Ctx, Outcome};
use biodata::DrugId;
use biomcp_adapters::dailymed::{self, CurrentLabel, Filter};
use biomcp_fetch::{Deadline, Leg, RequestError};
use biomcp_types::{DrugHeader, ReplyData};

pub(super) const UNCHECKED: &str = "Label currency wasn't checked with DailyMed.";
const ARCHIVED: &str = "DailyMed does not list this set as current.";

pub(super) fn current(
    leg: &Leg<'_>,
    filter: Filter<'_>,
) -> Result<Option<Vec<CurrentLabel>>, RequestError> {
    let listing = dailymed::current(leg, filter)?;
    if leg.take_report().stale {
        return Ok(None);
    }
    Ok(listing)
}

pub(super) fn revision(header: &DrugHeader, daily: u32) -> Option<String> {
    let open = header.version.as_ref()?.as_str();
    open.parse::<u32>()
        .is_ok_and(|version| version < daily)
        .then(|| {
            format!("openFDA supplies version {open}; DailyMed lists version {daily} for this set.")
        })
}

pub(super) fn check(cx: &Ctx<'_>, deadline: Deadline<'_>, id: &DrugId, parts: &mut [Outcome]) {
    if !parts
        .iter_mut()
        .any(|part| identity(&mut part.body).is_some())
    {
        return;
    }
    let leg = cx.fetch.leg(&dailymed::SPEC, deadline).fresh(cx.fresh);
    let listed = current(&leg, Filter::Set(id));
    for part in parts {
        let Some(header) = identity(&mut part.body) else {
            continue;
        };
        let notice = match &listed {
            Ok(Some(rows)) => rows.first().map_or_else(
                || Some(ARCHIVED.to_owned()),
                |row| revision(header, row.spl_version),
            ),
            Ok(None) | Err(_) => Some(UNCHECKED.to_owned()),
        };
        if let Some(notice) = notice {
            guide(part, notice);
        }
    }
}

pub(super) fn search(
    cx: &Ctx<'_>,
    deadline: Deadline<'_>,
    items: &[DrugHeader],
    out: &mut Outcome,
) {
    let leg = cx.fetch.leg(&dailymed::SPEC, deadline).fresh(cx.fresh);
    let mut archived = Vec::new();
    let mut unchecked = false;
    for item in items {
        match current(&leg, Filter::Set(&item.id)) {
            Ok(Some(rows)) if rows.is_empty() => archived.push(item.id.to_string()),
            Ok(Some(_)) => {}
            Ok(None) | Err(_) => {
                unchecked = true;
                break;
            }
        }
    }
    if !archived.is_empty() {
        guide(
            out,
            format!(
                "DailyMed does not list these sets as current: {}.",
                archived.join(", ")
            ),
        );
    }
    if unchecked {
        guide(out, UNCHECKED);
    }
}

pub(super) fn guide(out: &mut Outcome, message: impl Into<Box<str>>) {
    if let Some(source) = out
        .sources
        .iter_mut()
        .find(|source| source.source == SOURCE)
    {
        source.guide(message);
    }
}

pub(super) fn identity(body: &mut ReplyData) -> Option<&mut DrugHeader> {
    match body {
        ReplyData::DrugLabel {
            body: Some(body), ..
        } => Some(&mut body.identity),
        ReplyData::DrugCard {
            body: Some(body), ..
        } => Some(&mut body.header),
        _ => None,
    }
}
