//! DailyMed SPL label history fallback when Drugs@FDA does not hold a product (1714).
mod find;
mod list;
mod read;
mod reply;

use super::cber;
use crate::{Ctx, Outcome, status};
use biodata::{DrugId, PartialDate, Text};
use biomcp_adapters::{
    dailymed::{self, CurrentLabel, Filter, HistoryVersion},
    purple_book::CberProduct,
};
use biomcp_fetch::{Deadline, RequestError};
use biomcp_types::{
    DrugGet, DrugLabelHistory, DrugSection, DrugSource, Reason, ReplyBody, Source, SourceStatus,
};
use find::FoundSets;
use read::{SetHistory, Version};
use std::collections::BTreeMap;

/// Answer `label-history` for a CBER product absent from Drugs@FDA.
pub(super) fn for_cber(
    cx: &Ctx<'_>,
    query: &DrugGet,
    product: &CberProduct,
    mut discovery: Outcome,
) -> Outcome {
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    let bla = cber::application(product, &mut discovery.problems);
    let app = bla
        .as_ref()
        .and_then(|id| checked_text(&id.to_string(), Source::PurpleBook, &mut discovery.problems));
    let (found, unnamed) = find::discover_cber(cx, query, product, bla.as_ref(), deadline);
    let out = match found {
        FoundSets::One(current) => {
            // FDA's cell of several brands names no one label; the label's own title does.
            let brand = (!product.several_brands() && !product.brand().is_empty())
                .then(|| checked_text(product.brand(), Source::PurpleBook, &mut discovery.problems))
                .flatten();
            let mut out = run_set(
                cx,
                query,
                &current,
                (app.as_ref(), brand),
                deadline,
                discovery,
            );
            cber::disclose(cx, product, false, &mut out);
            out
        }
        FoundSets::Many(rows) => {
            let offered = unnamed.then_some(product);
            let mut out = find::multiple_sets(cx, query, app.as_ref(), &rows, offered, &discovery);
            cber::disclose(cx, product, false, &mut out);
            status::item(&mut out, true, false, unnamed);
            out
        }
        FoundSets::None => {
            let mut dm = biomcp_adapters::registry::outcome(Source::Dailymed, SourceStatus::Ok);
            dm.count = Some(0);
            dm.retrieved_count = Some(0);
            dm.guide(format!(
                "DailyMed lists no matching label set for this product. Search DailyMed: https://dailymed.nlm.nih.gov/dailymed/search.cfm?labeltype=all&query=BLA{}",
                product.number()
            ));
            discovery.sources.push(dm);
            cber::unresolved(cx, query, product, discovery)
        }
        FoundSets::Failed { source, local } => {
            if source.reason == Some(Reason::Disabled) {
                discovery.sources.push(source);
                cber::unresolved(cx, query, product, discovery)
            } else {
                find::failed_cber(cx, query, product, discovery, source, local)
            }
        }
    };
    command.finish(deadline.remaining());
    out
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
    match find::discover_filter(cx, Filter::Application(id), deadline) {
        FoundSets::One(current) => {
            let app = checked_text(&id.to_string(), Source::Dailymed, &mut out.problems);
            let base = std::mem::replace(
                out,
                status::empty(DrugLabelHistory::into_reply(query.clone(), None)),
            );
            *out = run_set(cx, query, &current, (app.as_ref(), None), deadline, base);
            true
        }
        FoundSets::Many(rows) => {
            let app = checked_text(&id.to_string(), Source::Dailymed, &mut out.problems);
            *out = find::multiple_sets(cx, query, app.as_ref(), &rows, None, out);
            true
        }
        FoundSets::None => {
            let mut dm = biomcp_adapters::registry::outcome(Source::Dailymed, SourceStatus::Ok);
            dm.count = Some(0);
            dm.retrieved_count = Some(0);
            dm.guide("DailyMed was checked and lists no matching label set for this product.");
            out.sources.push(dm);
            false
        }
        FoundSets::Failed { source, local } => {
            if source.reason == Some(Reason::Disabled) {
                out.sources.push(source);
                return false;
            }
            out.local = out.local.or(local);
            if let Some(fda) = out
                .sources
                .iter_mut()
                .find(|row| row.source == Source::Drugsfda)
            {
                fda.guide(format!(
                    "Drugs@FDA does not hold this application, and DailyMed could not be read. Search DailyMed: https://dailymed.nlm.nih.gov/dailymed/search.cfm?labeltype=all&query={id}"
                ));
            }
            out.sources.push(source);
            status::item(out, false, true, false);
            true
        }
    }
}

/// Answer `label-history` for an explicit DailyMed SPL set UUID (such as a multi-set choice).
pub(super) fn for_set(cx: &Ctx<'_>, query: &DrugGet, set_id: &DrugId) -> Outcome {
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    let base = status::empty(DrugLabelHistory::into_reply(query.clone(), None));
    let out = match find::discover_filter(cx, Filter::Set(set_id), deadline) {
        FoundSets::One(current) => run_set(cx, query, &current, (None, None), deadline, base),
        FoundSets::Many(rows) => find::multiple_sets(cx, query, None, &rows, None, &base),
        FoundSets::None => {
            let mut out = base;
            let mut dm = biomcp_adapters::registry::outcome(Source::Dailymed, SourceStatus::Ok);
            dm.count = Some(0);
            dm.retrieved_count = Some(0);
            out.sources.push(dm);
            status::item(&mut out, false, false, false);
            out
        }
        FoundSets::Failed { source, local } => {
            let mut out = base;
            out.local = local;
            out.sources.push(source);
            status::item(&mut out, false, true, false);
            out
        }
    };
    command.finish(deadline.remaining());
    out
}

/// After Drugs@FDA and all cross-source aliases confirmed no Drugs@FDA application holds a named
/// drug, check DailyMed for a matching brand set.
pub(super) fn after_drugsfda_miss(cx: &Ctx<'_>, query: &DrugGet, absent_out: Outcome) -> Outcome {
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    let out = match find::discover_name(cx, query.input(), deadline) {
        FoundSets::One(current) => run_set(cx, query, &current, (None, None), deadline, absent_out),
        FoundSets::Many(rows) => find::multiple_sets(cx, query, None, &rows, None, &absent_out),
        FoundSets::None => {
            let mut out = absent_out;
            let mut dm = biomcp_adapters::registry::outcome(Source::Dailymed, SourceStatus::Ok);
            dm.count = Some(0);
            dm.retrieved_count = Some(0);
            dm.guide("DailyMed was checked and lists no matching label set for this product.");
            out.sources.push(dm);
            out
        }
        FoundSets::Failed { source, local } => {
            if source.reason == Some(Reason::Disabled) {
                absent_out
            } else {
                let mut out = status::empty(DrugLabelHistory::into_reply(query.clone(), None));
                out.sources = absent_out.sources;
                out.problems = absent_out.problems;
                out.local = absent_out.local.or(local);
                out.sources.push(source);
                status::item(&mut out, false, true, false);
                out
            }
        }
    };
    command.finish(deadline.remaining());
    out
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

fn checked_text(
    value: &str,
    source: Source,
    problems: &mut Vec<biomcp_types::Problem>,
) -> Option<Text> {
    crate::next::checked(Text::new(value), source, problems)
}

fn run_set(
    cx: &Ctx<'_>,
    query: &DrugGet,
    current: &CurrentLabel,
    (app_number, preferred_name): (Option<&Text>, Option<Text>),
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
    if let Some(fda) = out
        .sources
        .iter_mut()
        .find(|row| row.source == Source::Drugsfda)
    {
        fda.guide("Drugs@FDA does not hold this product; read label history from DailyMed.");
    }
    dm_source.count = Some(raw_versions.len() as u64);
    dm_source.retrieved_count = Some(raw_versions.len() as u32);
    if truncated {
        dm_source.guide("DailyMed lists additional SPL history versions beyond this page.");
    }
    out.sources.push(dm_source);
    let identity = find::set_header(current, app_number, preferred_name, &mut out.problems);
    let read = match normalize_versions(current.setid(), raw_versions) {
        Ok(versions) if query.label_history().0.is_empty() => {
            list::list_versions(cx, query, identity, versions, truncated, &mut out)
        }
        Ok(versions) => read::search_versions(
            cx,
            query,
            SetHistory {
                identity,
                set_id: current.setid(),
                versions,
                truncated,
            },
            deadline,
            &mut out,
        ),
        Err(error) => Err(error),
    };
    if let Err(error) = read {
        out.local = out.local.or_else(|| status::local(error));
        status::item(&mut out, false, true, false);
    }
    out
}

fn normalize_versions(
    set_id: &DrugId,
    raw: Vec<HistoryVersion>,
) -> Result<Vec<Version>, RequestError> {
    let mut by_number: BTreeMap<u32, PartialDate> = BTreeMap::new();
    for row in raw {
        by_number
            .entry(row.spl_version())
            .or_insert_with(|| row.published_date());
    }
    let mut versions = Vec::with_capacity(by_number.len());
    for (number, published) in by_number {
        versions.push(Version {
            number,
            published,
            submission: text(&format!("SPL v{number}"))?,
            url: text(&format!(
                "https://dailymed.nlm.nih.gov/dailymed/drugInfo.cfm?setid={set_id}&version={number}"
            ))?,
        });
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
