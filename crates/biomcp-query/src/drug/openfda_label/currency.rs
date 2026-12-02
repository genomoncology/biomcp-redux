//! Report current-set membership independently of the version openFDA supplies.
use super::SOURCE;
use crate::{Ctx, Outcome};
use biodata::DrugId;
use biomcp_adapters::dailymed::{self, CurrentLabel, Filter};
use biomcp_fetch::{Deadline, Leg, RequestError};
use biomcp_types::{DrugHeader, ReplyData};
use std::collections::BTreeMap;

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
    let mut checks = PageChecks::new(items);
    let mut active = Vec::new();
    let mut archived = Vec::new();
    let mut unchecked = false;
    for item in items {
        match checks.listed(&leg, item) {
            Some(true) => active.push(item.id.to_string()),
            Some(false) => archived.push(item.id.to_string()),
            None => unchecked = true,
        }
    }
    if !active.is_empty() {
        guide(
            out,
            format!(
                "DailyMed lists these sets as current: {}.",
                active.join(", ")
            ),
        );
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

/// Share a product listing across rows of that name and an exact lookup across repeated IDs.
#[derive(Default)]
struct PageChecks<'a> {
    counts: BTreeMap<String, usize>,
    names: BTreeMap<String, Option<Vec<CurrentLabel>>>,
    sets: BTreeMap<&'a DrugId, Option<bool>>,
}

impl<'a> PageChecks<'a> {
    fn new(items: &[DrugHeader]) -> Self {
        let mut checks = Self::default();
        for name in items.iter().filter_map(|item| item.name.as_ref()) {
            *checks
                .counts
                .entry(name.as_str().to_lowercase())
                .or_default() += 1;
        }
        checks
    }

    fn listed(&mut self, leg: &Leg<'_>, item: &'a DrugHeader) -> Option<bool> {
        if let Some(name) = &item.name {
            let key = name.as_str().to_lowercase();
            if self.counts.get(&key).is_some_and(|count| *count > 1) {
                let listing = self.names.entry(key).or_insert_with(|| {
                    match current(leg, Filter::Name(name)) {
                        Ok(Some(rows)) => Some(rows),
                        Ok(None) | Err(_) => None,
                    }
                });
                if listing
                    .as_ref()
                    .is_some_and(|rows| rows.iter().any(|row| row.setid == item.id))
                {
                    return Some(true);
                }
            }
        }
        // A name listing can omit a set filed under another name. Confirm misses by set ID.
        *self
            .sets
            .entry(&item.id)
            .or_insert_with(|| match current(leg, Filter::Set(&item.id)) {
                Ok(Some(rows)) => Some(!rows.is_empty()),
                Ok(None) | Err(_) => None,
            })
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
