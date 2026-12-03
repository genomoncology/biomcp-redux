//! Compare the version openFDA supplies with DailyMed's current set listing.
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
    let listing = dailymed::current(leg, filter);
    if leg.take_report().stale {
        return Ok(None);
    }
    listing
}

enum Currency {
    Current,
    Archived,
    Older { open: u32, daily: u32 },
    Unchecked,
}

impl Currency {
    fn compare(header: &DrugHeader, active: Result<Option<u32>, ()>) -> Self {
        let daily = match active {
            Ok(Some(daily)) => daily,
            Ok(None) => return Self::Archived,
            Err(()) => return Self::Unchecked,
        };
        let open = header
            .version
            .as_ref()
            .and_then(|version| version.as_str().parse::<u32>().ok());
        match open {
            Some(open) if open == daily => Self::Current,
            Some(open) if open < daily => Self::Older { open, daily },
            _ => Self::Unchecked,
        }
    }

    fn notice(&self) -> Option<Box<str>> {
        match self {
            Self::Current => None,
            Self::Archived => Some(ARCHIVED.into()),
            Self::Older { open, daily } => Some(
                format!(
                    "openFDA supplies version {open}; DailyMed lists version {daily} for this set."
                )
                .into(),
            ),
            Self::Unchecked => Some(UNCHECKED.into()),
        }
    }
}

/// `Ok(None)` is an authoritative empty listing. A failed or stale check cannot establish that.
fn set_version(leg: &Leg<'_>, id: &DrugId) -> Result<Option<u32>, ()> {
    let rows = current(leg, Filter::Set(id)).ok().flatten().ok_or(())?;
    Ok(rows.first().map(|row| row.spl_version))
}

pub(super) fn check(cx: &Ctx<'_>, deadline: Deadline<'_>, id: &DrugId, parts: &mut [Outcome]) {
    if !parts
        .iter_mut()
        .any(|part| identity(&mut part.body).is_some())
    {
        return;
    }
    let leg = cx.fetch.leg(&dailymed::SPEC, deadline).fresh(cx.fresh);
    let listed = set_version(&leg, id);
    for part in parts {
        disclose(part, listed);
    }
}

/// Compare the listing to the record actually read, once per returned label.
pub(super) fn disclose(part: &mut Outcome, listed: Result<Option<u32>, ()>) {
    if let Some(header) = identity(&mut part.body) {
        let notice = Currency::compare(header, listed).notice();
        header.currency_notice.clone_from(&notice);
        if let Some(notice) = notice {
            guide(part, notice);
        }
    }
}

pub(super) fn search(
    cx: &Ctx<'_>,
    deadline: Deadline<'_>,
    items: &mut [DrugHeader],
    out: &mut Outcome,
) {
    let leg = cx.fetch.leg(&dailymed::SPEC, deadline).fresh(cx.fresh);
    let mut checks = PageChecks::new(items);
    let (mut active, mut archived, mut unchecked) = (Vec::new(), Vec::new(), false);
    let single = items.len() == 1;
    for item in items {
        let currency = Currency::compare(item, checks.listed(&leg, item));
        item.currency_notice = currency.notice();
        match currency {
            Currency::Current => active.push(item.id.to_string()),
            Currency::Archived => archived.push(item.id.to_string()),
            Currency::Older { .. } => {
                if let Some(message) = &item.currency_notice {
                    guide(
                        out,
                        if single {
                            message.clone()
                        } else {
                            format!("Set {}: {message}", item.id).into()
                        },
                    );
                }
            }
            Currency::Unchecked => unchecked = true,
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
struct PageChecks {
    counts: BTreeMap<String, usize>,
    names: BTreeMap<String, Option<Vec<CurrentLabel>>>,
    sets: BTreeMap<String, Result<Option<u32>, ()>>,
}

impl PageChecks {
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

    fn listed(&mut self, leg: &Leg<'_>, item: &DrugHeader) -> Result<Option<u32>, ()> {
        if let Some(version) = self.listed_by_name(&item.id) {
            return Ok(Some(version));
        }
        if let Some(name) = &item.name {
            let key = name.as_str().to_lowercase();
            if self.counts.get(&key).is_some_and(|count| *count > 1) {
                self.names
                    .entry(key)
                    .or_insert_with(|| current(leg, Filter::Name(name)).ok().flatten());
                if let Some(version) = self.listed_by_name(&item.id) {
                    return Ok(Some(version));
                }
            }
        }
        // A name listing can omit a set filed under another name. Confirm misses by set ID.
        *self
            .sets
            .entry(item.id.to_string())
            .or_insert_with(|| set_version(leg, &item.id))
    }

    fn listed_by_name(&self, id: &DrugId) -> Option<u32> {
        self.names
            .values()
            .filter_map(Option::as_ref)
            .flatten()
            .find(|row| row.setid == *id)
            .map(|row| row.spl_version)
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
