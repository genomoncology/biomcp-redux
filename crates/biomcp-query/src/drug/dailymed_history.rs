//! DailyMed SPL label history fallback when Drugs@FDA does not hold a product (1714).
mod list;
mod read;
mod reply;

use super::{
    cber,
    label_sets::{self, Unread},
};
use crate::{Ctx, Outcome, status};
use biodata::{DrugId, PartialDate, Text};
use biomcp_adapters::{
    dailymed::{self, CurrentLabel, Filter, HistoryVersion},
    purple_book::CberProduct,
};
use biomcp_fetch::{Deadline, RequestError};
use biomcp_types::{
    DrugGet, DrugLabelHistory, DrugSection, DrugSource, Reason, ReplyBody, Source, SourceOutcome,
    SourceState, SourceStatus,
};
use read::{SetHistory, Version};
use std::collections::BTreeMap;

const NOT_HELD: &str = "Drugs@FDA does not hold this product";
/// Drugs@FDA can hold longer names, as PLASMA-LYTE A for Plasma-Lyte.
pub(super) const NOT_NAMED: &str = "Drugs@FDA lists no application by exactly this name";
const NONE_LISTED: &str = "DailyMed was checked and lists no matching label set for this product.";

/// Answer `label-history` for a CBER product absent from Drugs@FDA.
pub(super) fn for_cber(
    cx: &Ctx<'_>,
    query: &DrugGet,
    product: &CberProduct,
    mut discovery: Outcome,
) -> Outcome {
    let url = format!(
        "https://dailymed.nlm.nih.gov/dailymed/search.cfm?labeltype=all&query=BLA{}",
        product.number()
    );
    match of_name(cx, query, &discovery) {
        Ok(Some(out)) => out,
        Ok(None) => {
            let mut dm = none_listed();
            dm.guide(format!(
                "DailyMed lists no matching label set for this product. Search DailyMed: {url}"
            ));
            discovery.sources.push(dm);
            cber::unresolved(cx, query, product, discovery)
        }
        Err(unread) if unread.source.reason == Some(Reason::Disabled) => {
            discovery.sources.push(*unread.source);
            cber::unresolved(cx, query, product, discovery)
        }
        Err(unread) => {
            let why = format!("{NOT_HELD}, and DailyMed could not be read. Search DailyMed: {url}");
            guide_fda(&mut discovery, &why);
            let mut out = failed(query, discovery, unread);
            cber::disclose(cx, product, false, &mut out);
            out
        }
    }
}

/// Answer `label-history` for a native application ID (such as `BLA125643`) absent from Drugs@FDA.
/// Returns `true` when DailyMed handled or failed the call; `false` when DailyMed cleanly has
/// zero matching sets so the caller keeps its existing absent reply.
pub(super) fn for_application(
    cx: &Ctx<'_>,
    query: &DrugGet,
    id: &DrugId,
    deadline: Deadline<'_>,
    out: &mut Outcome,
) -> bool {
    let found = match list(cx, deadline, Filter::Application(id)) {
        Ok(rows) => rows,
        Err(Unread { source, local }) => {
            if source.reason == Some(Reason::Disabled) {
                out.sources.push(*source);
                return false;
            }
            out.local = out.local.or(local);
            guide_fda(
                out,
                &format!(
                    "Drugs@FDA does not hold this application, and DailyMed could not be read. Search DailyMed: https://dailymed.nlm.nih.gov/dailymed/search.cfm?labeltype=all&query={id}"
                ),
            );
            out.sources.push(*source);
            status::item(out, false, true, false);
            return true;
        }
    };
    *out = match found.as_slice() {
        [] => {
            let mut dm = none_listed();
            dm.guide(NONE_LISTED);
            out.sources.push(dm);
            return false;
        }
        [only] => {
            let app = label_sets::application_text(Some(id), &mut out.problems);
            run_set(cx, query, only, (app, None, NOT_HELD), deadline, based(query, out))
        }
        rows => {
            let says = format!("{NOT_HELD}. {}", label_sets::choice(rows.len()));
            offer(cx, query, (rows, Some(id)), (&says, false), out)
        }
    };
    true
}

/// Answer `label-history` for an explicit DailyMed SPL set UUID (such as a multi-set choice).
pub(super) fn for_set(cx: &Ctx<'_>, query: &DrugGet, set_id: &DrugId) -> Outcome {
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    let base = status::empty(DrugLabelHistory::into_reply(query.clone(), None));
    // A set ID finds one set or none; the listing refuses any other answer.
    let found = list(cx, deadline, Filter::Set(set_id)).map(|rows| rows.into_iter().next());
    let out = match found {
        Ok(Some(current)) => run_set(cx, query, &current, (None, None, NOT_HELD), deadline, base),
        Ok(None) => {
            let mut out = base;
            out.sources.push(none_listed());
            status::item(&mut out, false, false, false);
            out
        }
        Err(unread) => failed(query, base, unread),
    };
    command.finish(deadline.remaining());
    out
}

/// After Drugs@FDA and the names that other sources state found nothing, say what DailyMed has.
pub(super) fn after_drugsfda_miss(cx: &Ctx<'_>, query: &DrugGet, mut absent: Outcome) -> Outcome {
    match of_name(cx, query, &absent) {
        Ok(Some(out)) => out,
        Ok(None) => {
            let mut dm = none_listed();
            dm.guide(NONE_LISTED);
            absent.sources.push(dm);
            absent
        }
        Err(unread) if unread.source.reason == Some(Reason::Disabled) => absent,
        Err(unread) => failed(query, based(query, &absent), unread),
    }
}

/// What DailyMed has for the name itself: its one own label, or the sets to choose from.
pub(super) fn of_name(
    cx: &Ctx<'_>,
    query: &DrugGet,
    missed: &Outcome,
) -> Result<Option<Outcome>, Unread> {
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    let found = label_sets::of(cx, deadline, &dailymed::LABEL_SPEC, query.input())?;
    let Some(found) = found else {
        return Ok(None);
    };
    let why = if found.licences.is_empty() {
        NOT_NAMED
    } else {
        NOT_HELD
    };
    let mut out = if let Some(current) = &found.open {
        let mut base = based(query, missed);
        let app = label_sets::application_text(found.application.as_ref(), &mut base.problems);
        // FDA's cell of several brands names no one label; the label's own title does.
        let brand = match found.licences.as_slice() {
            [only] if !only.several_brands() && !only.brand().is_empty() => {
                crate::next::checked(Text::new(only.brand()), Source::PurpleBook, &mut base.problems)
            }
            _ => None,
        };
        let mut out = run_set(cx, query, current, (app, brand, why), deadline, base);
        if !found.says.is_empty()
            && let Some(dm) = out.sources.iter_mut().rfind(|row| row.source == Source::Dailymed)
        {
            dm.guide(found.says.as_str());
        }
        label_sets::offer_others(cx, query, &found, &mut out);
        if found.partial && out.status() == biomcp_types::Status::Complete {
            status::item(&mut out, true, false, true);
        }
        out
    } else {
        let says = format!("{why}. {}", found.says);
        let sets = (found.rows.as_slice(), found.application.as_ref());
        offer(cx, query, sets, (&says, found.partial), missed)
    };
    if let [only] = found.licences.as_slice() {
        cber::disclose(cx, only, false, &mut out);
    }
    command.finish(deadline.remaining());
    Ok(Some(out))
}

/// Whether a reply opens a label history that DailyMed holds.
pub(super) fn is_opened(out: &Outcome) -> bool {
    matches!(&out.body, biomcp_types::ReplyData::DrugLabelHistory { body: Some(_), .. })
        && out.sources.iter().any(|row| row.source == Source::Dailymed && row.state == SourceState::Ok)
}

fn offer(
    cx: &Ctx<'_>,
    query: &DrugGet,
    sets: (&[CurrentLabel], Option<&DrugId>),
    says: (&str, bool),
    base: &Outcome,
) -> Outcome {
    label_sets::offer(cx, query, sets, says, base, |set| {
        Text::new(&set.to_string())
            .map_err(|_| biomcp_types::QueryInvalid::new(&["input"]))
            .and_then(|set| query.with_name(set))
    })
}

/// An empty history that keeps what was asked before.
fn based(query: &DrugGet, before: &Outcome) -> Outcome {
    let mut out = status::empty(DrugLabelHistory::into_reply(query.clone(), None));
    out.sources.clone_from(&before.sources);
    out.problems.clone_from(&before.problems);
    out.local = before.local;
    out
}

fn failed(query: &DrugGet, mut out: Outcome, unread: Unread) -> Outcome {
    out.body = DrugLabelHistory::into_reply(query.clone(), None);
    out.local = out.local.or(unread.local);
    out.sources.push(*unread.source);
    status::item(&mut out, false, true, false);
    out
}

fn guide_fda(out: &mut Outcome, message: &str) {
    if let Some(fda) = out.sources.iter_mut().find(|row| row.source == Source::Drugsfda) {
        fda.guide(message);
    }
}

/// Every set a filter finds. A cut page can't show which sets there are.
fn list(
    cx: &Ctx<'_>,
    deadline: Deadline<'_>,
    filter: Filter<'_>,
) -> Result<Vec<CurrentLabel>, Unread> {
    let leg = cx.fetch.leg(&dailymed::LABEL_SPEC, deadline).fresh(cx.fresh);
    match dailymed::current(&leg, filter) {
        Ok(rows) => {
            drop(leg.finish());
            rows.ok_or_else(Unread::unlisted)
        }
        Err(error) => Err(Unread::request(leg, error)),
    }
}

/// DailyMed answered, and lists nothing.
fn none_listed() -> SourceOutcome {
    let mut dm = biomcp_adapters::registry::outcome(Source::Dailymed, SourceStatus::Ok);
    dm.count = Some(0);
    dm.retrieved_count = Some(0);
    dm
}

/// Whether `query` asks for `label-history` by an explicit DailyMed SPL set UUID.
pub(super) fn spl_set_id(query: &DrugGet) -> Option<DrugId> {
    if query.source() != DrugSource::Drugsfda || query.sections() != [DrugSection::LabelHistory] {
        return None;
    }
    let raw = query.input().as_str();
    let bytes = raw.as_bytes();
    let uuid = bytes.len() == 36
        && bytes.iter().enumerate().all(|(i, b)| match i {
            8 | 13 | 18 | 23 => *b == b'-',
            _ => b.is_ascii_hexdigit(),
        });
    if !uuid {
        return None;
    }
    match raw.parse::<DrugId>() {
        Ok(id) if DrugSource::OpenfdaLabel.accepts(&id) => Some(id),
        _ => None,
    }
}

pub(super) fn text(value: &str) -> Result<Text, RequestError> {
    Text::from_source(value).map_err(|_| biomcp_fetch::bad_reply(Source::Dailymed, Some(200)))
}

fn run_set(
    cx: &Ctx<'_>,
    query: &DrugGet,
    current: &CurrentLabel,
    (app_number, preferred_name, why): (Option<Text>, Option<Text>, &str),
    deadline: Deadline<'_>,
    mut out: Outcome,
) -> Outcome {
    out.body = DrugLabelHistory::into_reply(query.clone(), None);
    out.next.clear();
    out.incomplete.clear();
    let leg = cx
        .fetch
        .leg(&dailymed::LABEL_SPEC, deadline)
        .fresh(cx.fresh);
    let result = dailymed::history_label(&leg, current.setid());
    let error = result.as_ref().err().copied();
    let mut dm_source = status::source(Source::Dailymed, leg.finish(), error);
    let (raw_versions, truncated) = match result {
        Ok(pair) => pair,
        Err(error) => {
            out.local = out.local.or_else(|| status::local(error));
            out.sources.push(dm_source);
            status::item(&mut out, false, true, false);
            return out;
        }
    };
    guide_fda(&mut out, &format!("{why}; read label history from DailyMed."));
    dm_source.count = Some(raw_versions.len() as u64);
    dm_source.retrieved_count = Some(raw_versions.len() as u32);
    if truncated {
        dm_source.guide("DailyMed lists additional SPL history versions beyond this page.");
    }
    out.sources.push(dm_source);
    let identity = label_sets::header(
        current,
        app_number.as_ref(),
        preferred_name,
        &mut out.problems,
    );
    let read = normalize_versions(current.setid(), raw_versions).and_then(|versions| {
        if let Some(shared) = shared_numbers(&versions)
            && let Some(dm) = out.sources.last_mut()
        {
            dm.guide(shared);
        }
        if query.label_history().0.is_empty() {
            return list::list_versions(cx, query, identity, versions, truncated, &mut out);
        }
        let history = SetHistory {
            identity,
            set_id: current.setid(),
            versions,
            truncated,
        };
        read::search_versions(cx, query, history, deadline, &mut out)
    });
    if let Err(error) = read {
        out.local = out.local.or_else(|| status::local(error));
        status::item(&mut out, false, true, false);
    }
    out
}

/// DailyMed's versions, oldest first. It can give two published days one number, and serves one
/// file for the number, so neither of those is readable on its own.
fn normalize_versions(
    set_id: &DrugId,
    raw: Vec<HistoryVersion>,
) -> Result<Vec<Version>, RequestError> {
    let mut days: BTreeMap<u32, Vec<PartialDate>> = BTreeMap::new();
    for row in raw {
        let listed = days.entry(row.spl_version()).or_default();
        if !listed.contains(&row.published_date()) {
            listed.push(row.published_date());
        }
    }
    let mut versions = Vec::with_capacity(days.len());
    for (number, listed) in days {
        for &published in &listed {
            versions.push(Version {
                number,
                shared: listed.len() > 1,
                published,
                submission: text(&format!("SPL v{number}"))?,
                url: text(&format!(
                    "https://dailymed.nlm.nih.gov/dailymed/drugInfo.cfm?setid={set_id}&version={number}"
                ))?,
            });
        }
    }
    versions.sort_by_key(|v| {
        (
            v.published.year(),
            v.published.month().unwrap_or(0),
            v.published.day().unwrap_or(0),
            v.number,
        )
    });
    Ok(versions)
}

/// Name the versions that share a number.
fn shared_numbers(versions: &[Version]) -> Option<String> {
    let named: Vec<String> = versions
        .iter()
        .filter(|v| v.shared)
        .map(|v| format!("{} ({})", v.submission.as_str(), v.published))
        .collect();
    (!named.is_empty()).then(|| {
        format!(
            "DailyMed gives one number to several versions and serves one file for it, so --find can't read them: {}.",
            named.join(", ")
        )
    })
}
