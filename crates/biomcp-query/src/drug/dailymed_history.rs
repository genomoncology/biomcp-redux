//! DailyMed SPL label history fallback when Drugs@FDA does not hold a product (1714).
mod find;
mod list;
mod read;
mod reply;

use super::{
    cber,
    label_sets::{self, Asker, Listings, Sets, Unread},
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
    SourceStatus,
};
use read::{SetHistory, Version};
use std::collections::BTreeMap;

const NOT_HELD: &str = "Drugs@FDA does not hold this product";
/// Drugs@FDA can hold longer names, as PLASMA-LYTE A for Plasma-Lyte.
const NOT_NAMED: &str = "Drugs@FDA lists no application by exactly this name";
const NONE_LISTED: &str = "DailyMed was checked and lists no matching label set for this product.";

/// Answer `label-history` for a CBER product absent from Drugs@FDA.
pub(super) fn for_cber(
    cx: &Ctx<'_>,
    query: &DrugGet,
    product: &CberProduct,
    mut discovery: Outcome,
) -> Outcome {
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    let Some(bla) = cber::application(product, &mut discovery.problems) else {
        return cber::unresolved(cx, query, product, discovery);
    };
    let app = checked_text(
        &bla.to_string(),
        Source::PurpleBook,
        &mut discovery.problems,
    );
    let offer = |rows: &[CurrentLabel], app: Option<&Text>, says: String, partial: bool| {
        let guide = format!("{NOT_HELD}. {says}");
        let mut out = find::multiple_sets(cx, query, app, (rows, partial), &guide, &discovery);
        cber::disclose(cx, product, false, &mut out);
        status::item(&mut out, true, false, partial);
        out
    };
    let out = match listings(cx, deadline).of_product(query.input(), product, &bla) {
        Ok(Sets::One(current)) => {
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
        Ok(Sets::Many(rows)) => offer(&rows, app.as_ref(), label_sets::choice(rows.len()), false),
        Ok(Sets::Generic(rows)) => offer(&rows, None, label_sets::choice(rows.len()), false),
        Ok(Sets::OtherNames(rows)) => {
            let says = label_sets::other_names(product, rows.len());
            offer(&rows, app.as_ref(), says, true)
        }
        Ok(Sets::OtherLicences(rows)) => offer(
            &rows,
            None,
            label_sets::other_licences(product, rows.len()),
            true,
        ),
        Ok(Sets::None) => {
            let mut dm = none_listed();
            dm.guide(format!(
                "DailyMed lists no matching label set for this product. Search DailyMed: https://dailymed.nlm.nih.gov/dailymed/search.cfm?labeltype=all&query=BLA{}",
                product.number()
            ));
            discovery.sources.push(dm);
            cber::unresolved(cx, query, product, discovery)
        }
        Err(unread) if unread.source.reason == Some(Reason::Disabled) => {
            discovery.sources.push(*unread.source);
            cber::unresolved(cx, query, product, discovery)
        }
        Err(unread) => find::failed_cber(cx, query, product, discovery, unread),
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
    match listings(cx, deadline).list(Filter::Application(id)) {
        Ok(rows) => {
            let app = checked_text(&id.to_string(), Source::Dailymed, &mut out.problems);
            match label_sets::one_or_many(rows) {
                Sets::One(current) => {
                    let base = std::mem::replace(
                        out,
                        status::empty(DrugLabelHistory::into_reply(query.clone(), None)),
                    );
                    *out = run_set(cx, query, &current, (app.as_ref(), None), deadline, base);
                    true
                }
                Sets::Many(rows) => {
                    let guide = format!("{NOT_HELD}. {}", label_sets::choice(rows.len()));
                    *out =
                        find::multiple_sets(cx, query, app.as_ref(), (&rows, false), &guide, out);
                    true
                }
                _ => {
                    let mut dm = none_listed();
                    dm.guide(NONE_LISTED);
                    out.sources.push(dm);
                    false
                }
            }
        }
        Err(Unread { source, local }) => {
            if source.reason == Some(Reason::Disabled) {
                out.sources.push(*source);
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
            out.sources.push(*source);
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
    // A set ID finds one set or none; the listing refuses any other answer.
    let found = listings(cx, deadline)
        .list(Filter::Set(set_id))
        .map(|rows| rows.into_iter().next());
    let out = match found {
        Ok(Some(current)) => run_set(cx, query, &current, (None, None), deadline, base),
        Ok(None) => {
            let mut out = base;
            out.sources.push(none_listed());
            status::item(&mut out, false, false, false);
            out
        }
        Err(Unread { source, local }) => {
            let mut out = base;
            out.local = local;
            out.sources.push(*source);
            status::item(&mut out, false, true, false);
            out
        }
    };
    command.finish(deadline.remaining());
    out
}

/// After Drugs@FDA and all cross-source aliases confirmed no Drugs@FDA application holds a named
/// drug, offer what DailyMed lists under that name.
pub(super) fn after_drugsfda_miss(cx: &Ctx<'_>, query: &DrugGet, absent_out: Outcome) -> Outcome {
    let mut base = status::empty(DrugLabelHistory::into_reply(query.clone(), None));
    base.problems.clone_from(&absent_out.problems);
    base.sources.clone_from(&absent_out.sources);
    match of_name(cx, query, base) {
        Ok(Some(out)) => out,
        Ok(None) => {
            let mut out = absent_out;
            let mut dm = none_listed();
            dm.guide(NONE_LISTED);
            out.sources.push(dm);
            out
        }
        Err(unread) if unread.source.reason == Some(Reason::Disabled) => absent_out,
        Err(unread) => failed_name(query, absent_out, unread),
    }
}

/// The proper name of several CBER licences: no other source is asked which one it means.
pub(super) fn of_shared_name(cx: &Ctx<'_>, query: &DrugGet, missed: &Outcome) -> Option<Outcome> {
    if query.source() != DrugSource::Drugsfda
        || query.sections() != [DrugSection::LabelHistory]
        || cber::products(cx, query.input()).is_empty()
    {
        return None;
    }
    let base = || {
        let mut out = status::empty(DrugLabelHistory::into_reply(query.clone(), None));
        out.sources.clone_from(&missed.sources);
        out
    };
    of_name(cx, query, base()).unwrap_or_else(|unread| Some(failed_name(query, base(), unread)))
}

/// A name that another source led to one CBER brand can be the generic name of several. What
/// DailyMed lists under the asked name itself comes first; `None` when it lists nothing.
pub(super) fn under_asked_name(cx: &Ctx<'_>, query: &DrugGet, found: &Outcome) -> Option<Outcome> {
    if query.source() != DrugSource::Drugsfda
        || query.sections() != [DrugSection::LabelHistory]
        || !found
            .sources
            .iter()
            .any(|row| row.source == Source::Dailymed)
    {
        return None;
    }
    let mut base = status::empty(DrugLabelHistory::into_reply(query.clone(), None));
    base.sources.push(biomcp_adapters::registry::outcome(
        Source::Drugsfda,
        SourceStatus::Ok,
    ));
    of_name(cx, query, base).unwrap_or_else(|unread| {
        let base = status::empty(DrugLabelHistory::into_reply(query.clone(), None));
        Some(failed_name(query, base, unread))
    })
}

fn of_name(cx: &Ctx<'_>, query: &DrugGet, base: Outcome) -> Result<Option<Outcome>, Unread> {
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    let products = cber::products(cx, query.input());
    let sets = listings(cx, deadline).of_name(query.input(), &products)?;
    let out = match sets {
        Sets::One(current) => Some(run_set(cx, query, &current, (None, None), deadline, base)),
        Sets::Many(rows)
        | Sets::Generic(rows)
        | Sets::OtherNames(rows)
        | Sets::OtherLicences(rows) => {
            let guide = format!("{NOT_NAMED}. {}", label_sets::choice(rows.len()));
            Some(find::multiple_sets(
                cx,
                query,
                None,
                (&rows, false),
                &guide,
                &base,
            ))
        }
        Sets::None => None,
    };
    command.finish(deadline.remaining());
    Ok(out)
}

fn failed_name(query: &DrugGet, absent: Outcome, unread: Unread) -> Outcome {
    let mut out = status::empty(DrugLabelHistory::into_reply(query.clone(), None));
    out.sources = absent.sources;
    out.problems = absent.problems;
    out.local = absent.local.or(unread.local);
    out.sources.push(*unread.source);
    status::item(&mut out, false, true, false);
    out
}

fn listings<'a>(cx: &'a Ctx<'a>, deadline: Deadline<'a>) -> Listings<'a> {
    Listings {
        cx,
        deadline,
        asker: Asker::History,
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
        let why = if app_number.is_some() {
            NOT_HELD
        } else {
            NOT_NAMED
        };
        fda.guide(format!("{why}; read label history from DailyMed."));
    }
    dm_source.count = Some(raw_versions.len() as u64);
    dm_source.retrieved_count = Some(raw_versions.len() as u32);
    if truncated {
        dm_source.guide("DailyMed lists additional SPL history versions beyond this page.");
    }
    out.sources.push(dm_source);
    let identity = find::set_header(current, app_number, preferred_name, &mut out.problems);
    let versions = normalize_versions(current.setid(), raw_versions);
    if let Ok(versions) = &versions
        && let Some(shared) = shared_numbers(versions)
        && let Some(dm) = out.sources.last_mut()
    {
        dm.guide(shared);
    }
    let read = match versions {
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
