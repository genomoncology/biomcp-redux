//! Search current SPL labels by name or indication.
use super::{SOURCE, currency, names, search_page};
use crate::drug::combined::{Attempt, Combination};
use crate::{Ctx, Outcome, status};
use biomcp_adapters::openfda_label as source;
use biomcp_types::{DrugPage, DrugSearch, ReplyBody};

pub(in crate::drug) fn search(cx: &Ctx<'_>, query: &DrugSearch) -> Outcome {
    run(cx, query, false)
}

/// Every name, indication and text step has the same label filters. A current
/// zero for those filters alone rules out every remaining spelling. An unread
/// or stale filter search proves nothing, so keep the ordinary exact retries.
pub(in crate::drug) fn empty_scope(cx: &Ctx<'_>, query: &DrugSearch) -> bool {
    if query.indication().is_none() && query.mechanism_of_action().is_none() {
        return false;
    }
    let Some(scope) = source::scope(query) else {
        return false;
    };
    let command = cx.fetch.command_deadline(cx.budget);
    let leg = cx
        .fetch
        .leg(&source::SPEC, command.deadline())
        .fresh(cx.fresh);
    let untagged = source::untagged_scope(query);
    let probe = source::search_scoped(&leg, &scope, untagged.as_deref(), None, 1, 0);
    command.finish(leg.command_remaining());
    let report = leg.finish();
    !report.stale
        && report.failures.is_empty()
        && probe.page.is_ok_and(|page| page.window.total() == Some(0))
}

/// A get with one match checks the label version from its final record read.
pub(in crate::drug) fn application(cx: &Ctx<'_>, query: &DrugSearch) -> Outcome {
    run(cx, query, true)
}

fn run(cx: &Ctx<'_>, query: &DrugSearch, read_single: bool) -> Outcome {
    let mut out = super::super::empty(
        (DrugPage {
            items: Box::default(),
            total: None,
            application_type_matched: None,
            application_type_not_stated: None,
        })
        .with_query(query.clone()),
    );
    let command = cx.fetch.command_deadline(cx.budget);
    let mut deadline = command.deadline();
    let leg = cx.fetch.leg(&source::SPEC, deadline).fresh(cx.fresh);
    let mut attempt = combination(&leg, query, read_single);
    let mut expanded = if attempt.page.is_none()
        && query.widens_drug_names()
        && (query.name_snapshot().is_some() || !cx.fetch.disabled(SOURCE))
        && names::typed(query).is_some()
    {
        match names::prepare(cx, query, &mut deadline) {
            Ok(Some(saved)) => Some(saved),
            Ok(None) => {
                super::super::widen::missing(query, &mut out);
                return out;
            }
            Err(error) => {
                out.local = Some(error);
                return out;
            }
        }
    } else {
        None
    };
    let Some(discovery) = attempt
        .page
        .take()
        .or_else(|| discover_page(&leg, query, expanded.as_mut()))
    else {
        return super::super::unsupported(query.source(), out);
    };
    let application_types = discovery.application_types;
    let free_text = discovery.free_text.clone();
    let mut extra = Vec::new();
    let (window, error) = match headers(
        discovery,
        query,
        attempt.combined.as_ref(),
        &mut out,
        &mut extra,
    ) {
        Ok(window) => (Some(window), None),
        Err(error) => (None, Some(error)),
    };
    out.local = error.or(attempt.error).and_then(status::local);
    let mut report = status::source(SOURCE, attempt.finish(leg), error);
    if let Some(c) = &attempt.combined {
        c.guide(&mut report, &extra);
        report.guide("Labels without an ingredient list may be missing.");
    }
    out.sources.push(report);
    let sent = super::super::widen::retain(
        cx,
        query,
        expanded.as_ref(),
        deadline,
        window.is_some(),
        &mut out,
    );
    search_page::mechanism(query, &mut out);
    disclosure(&mut out, free_text);
    if let Some(window) = window {
        search_page::apply(cx, &sent, window, application_types, read_single, &mut out);
    }
    status::search(&mut out);
    names::finish(query, expanded, &mut out);
    attempt.explain(&mut out);
    check_currency(cx, deadline, read_single, &mut out);
    command.finish(deadline.remaining());
    out
}

fn combination(
    leg: &biomcp_fetch::Leg<'_>,
    query: &DrugSearch,
    read_single: bool,
) -> Attempt<source::Search> {
    if read_single {
        Attempt::ordinary()
    } else {
        Attempt::search(leg, query, |terms| {
            let result = together(leg, query, terms);
            let empty = result
                .page
                .as_ref()
                .is_ok_and(|p| p.window.total() == Some(0));
            (result, empty)
        })
    }
}

fn check_currency(
    cx: &Ctx<'_>,
    deadline: biomcp_fetch::Deadline<'_>,
    read_single: bool,
    out: &mut Outcome,
) {
    let will_read = read_single
        && out.page.as_ref().is_some_and(|page| page.total == 1)
        && !out.dropped
        && out
            .sources
            .iter()
            .all(|source| source.state == biomcp_types::SourceState::Ok);
    if !will_read {
        currency::search(cx, deadline, out);
    }
}

fn headers(
    discovery: source::Search,
    query: &DrugSearch,
    combined: Option<&Combination>,
    out: &mut Outcome,
    extra: &mut Vec<String>,
) -> Result<biomcp_adapters::NativeWindow<biomcp_types::DrugHeader>, biomcp_fetch::RequestError> {
    let page = discovery.page?;
    out.problems.extend(page.problems);
    let items = search_page::headers(&page.window.rows, discovery.confirmed_rows, query)?;
    if let Some(c) = combined {
        extra.extend(
            page.window
                .rows
                .iter()
                .zip(&items)
                .filter(|(row, _)| {
                    row.substances()
                        .chain(row.generic_names())
                        .any(|cell| c.has_extra(cell))
                })
                .map(|(_, item)| item.id.to_string()),
        );
    }
    Ok(page.window.with_rows(items))
}

fn together(leg: &biomcp_fetch::Leg<'_>, query: &DrugSearch, terms: String) -> source::Search {
    let scoped = |scope: String| format!("({terms}) AND {scope}");
    let scope = source::scope(query).map_or_else(|| terms.clone(), scoped);
    let untagged = source::untagged_scope(query).map(scoped);
    source::search_scoped(
        leg,
        &scope,
        untagged.as_deref(),
        None,
        query.limit(),
        query.offset(),
    )
}

fn discover_page(
    leg: &biomcp_fetch::Leg<'_>,
    query: &DrugSearch,
    expanded: Option<&mut names::Saved>,
) -> Option<source::Search> {
    if let Some(saved) = expanded {
        return Some(names::search(leg, query, saved));
    }
    // Without a widened group the typed name, if any, is sent as typed.
    let typed = query.query().map(crate::drug::search_names::as_typed);
    let untagged = source::untagged_scope(query);
    match (source::scope(query), typed.as_ref()) {
        (Some(scope), name) => Some(source::search_scoped(
            leg,
            &scope,
            untagged.as_deref(),
            name,
            query.limit(),
            query.offset(),
        )),
        (None, Some(name)) => Some(source::search(leg, name, query.limit(), query.offset())),
        (None, None) => None,
    }
}

fn disclosure(out: &mut Outcome, selector: Option<biodata::Text>) {
    if let Some(selector) = selector
        && let Some(source) = out.sources.first_mut()
    {
        source.term = Some(selector);
        source
            .notices
            .push(biomcp_types::SourceNotice::RequestGuidance {
            data_date: None,
            message:
                "Exact and word name searches found no matching product; searched label free text."
                    .into(),
            retry_after_seconds: None,
        });
    }
}
