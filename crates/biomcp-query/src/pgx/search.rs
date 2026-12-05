//! PGx discovery keeps CPIC pairs and ClinPGx annotations in separate replies.
use super::{finish, next, page_info};
use crate::{Ctx, Outcome, status};
use biomcp_adapters::{clinpgx, cpic};
use biomcp_fetch::Leg;
use biomcp_types::{
    PgxDiscovery, PgxHeader, PgxPage, PgxSearch, PgxSearchHeader, PgxSource, PgxTotalKind,
    ReplyBody, Request, Source, Status,
};

pub(crate) fn search(cx: &Ctx<'_>, query: &PgxSearch) -> Outcome {
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    let source = query.source();
    let spec = match source {
        PgxSource::Cpic => &cpic::SPEC,
        PgxSource::Clinpgx => &clinpgx::SPEC,
    };
    let leg = cx.fetch.leg(spec, deadline).fresh(cx.fresh);
    let (mut out, consumed) = match source {
        PgxSource::Cpic => other_names(cx, deadline, query, pairs(leg, query)),
        PgxSource::Clinpgx => clinical(cx, deadline, leg, query),
    };
    out.next = next::steps_with(&Request::SearchPgx(query.clone()), &mut out, Some(consumed));
    command.finish(deadline.remaining());
    out
}

/// Most other names tried, one CPIC request each, after the typed name finds no pair.
const OTHER_NAMES: usize = 4;

/// CPIC lists each drug under one name, so a brand or abbreviation such as Adrucil or 5-FU
/// finds no pair. When the typed name finds none, the drug's other names, as trial and article
/// search widen them, are tried in turn, and the reply names the one that answered.
fn other_names<'a>(
    cx: &Ctx<'a>,
    deadline: biomcp_fetch::Deadline<'a>,
    query: &PgxSearch,
    (mut out, consumed, empty): (Outcome, u32, bool),
) -> (Outcome, u32) {
    let Some(drug) = query.drug() else {
        return (out, consumed);
    };
    if !empty || query.offset() != 0 {
        return (out, consumed);
    }
    let asked = out.sources.len();
    let mut lookup = deadline;
    let resolved = crate::drug::search_names::bounded(&mut lookup, |lookup| {
        crate::drug::search_names::resolve(
            cx,
            drug,
            &mut out,
            lookup,
            crate::drug::search_names::any,
        )
    });
    let others = resolved
        .names
        .iter()
        .filter(|name| !name.as_str().eq_ignore_ascii_case(drug.as_str()))
        .take(OTHER_NAMES);
    for name in others {
        let leg = cx.fetch.leg(&cpic::SPEC, lookup).fresh(cx.fresh);
        let (mut found, found_consumed, none) = pairs(leg, &query.with_drug(name.clone()));
        if !none && found.status() != Status::Failed {
            if let Some(source) = found.sources.first_mut() {
                source.guide(format!(
                    "CPIC lists no pair under \"{drug}\"; it lists this drug as \"{name}\", \
                     one of the drug's other names, and these are its pairs."
                ));
            }
            found.sources.splice(0..0, out.sources.drain(asked..));
            status::append(&mut found.problems, std::mem::take(&mut out.problems));
            return (found, found_consumed);
        }
    }
    (out, consumed)
}

fn header(query: &PgxSearch) -> PgxSearchHeader {
    PgxSearchHeader {
        source: query.source(),
        drug: query.drug().cloned(),
        variant: query.variant().copied(),
    }
}

fn pairs(leg: Leg<'_>, query: &PgxSearch) -> (Outcome, u32, bool) {
    let gene = query.gene().zip(query.gene_context());
    let header = header(query);
    let body = |items: Vec<_>, total| {
        let page = page_info(query.offset(), items.len(), total);
        let items = items.into();
        if let Some((symbol, context)) = &gene {
            PgxPage {
                header: PgxHeader {
                    gene: (*symbol).clone(),
                    source: query.source(),
                },
                page,
                items,
            }
            .with_query(context.clone())
        } else {
            PgxDiscovery::Pairs {
                header: header.clone(),
                page,
                items,
            }
            .with_query(query.clone())
        }
    };
    let mut consumed = 0;
    let mut empty_pairs = false;
    let mut problems = Vec::new();
    let mut refusals = biomcp_adapters::Refusal::None;
    let reply = cpic::search(&leg, query).map(|page| {
        empty_pairs = page.total == 0;
        refusals = page.refusals;
        problems = page.problems;
        consumed = page.consumed;
        body(page.items, page.total)
    });
    leg.retain_reply_copies();
    let mut out = finish(leg, reply, body(vec![], 0), query.source().source());
    if empty_pairs && let Some(source) = out.sources.first_mut() {
        source.guide(cpic::PAIR_SCOPE);
    }
    out.include_refusals(refusals);
    status::append(&mut out.problems, problems);
    (out, consumed, empty_pairs)
}

fn clinical(
    cx: &Ctx<'_>,
    deadline: biomcp_fetch::Deadline<'_>,
    leg: Leg<'_>,
    query: &PgxSearch,
) -> (Outcome, u32) {
    let header = header(query);
    let body = |items: Vec<_>, total| {
        let mut page = page_info(query.offset(), items.len(), total);
        page.total_kind = PgxTotalKind::Observed;
        PgxDiscovery::Clinical {
            header: header.clone(),
            page,
            items: items.into(),
        }
        .with_query(query.clone())
    };
    let mut consumed = 0;
    let mut total = 0;
    let mut problems = Vec::new();
    let mut refusals = biomcp_adapters::Refusal::None;
    // ClinPGx matches drug names case-sensitively; CPIC's case-insensitive drug match supplies
    // the ClinPGx accession when it knows the drug, and otherwise the name goes as typed.
    let mut lookup = None;
    let chemical = match query.drug() {
        Some(drug) if query.variant().is_none() && !cx.fetch.disabled(Source::Cpic) => {
            let cpic_leg = cx.fetch.leg(&cpic::SPEC, deadline).fresh(cx.fresh);
            let chemical = match cpic::clinpgx_drug(&cpic_leg, drug.as_str()) {
                Ok(chemical) => chemical,
                Err(error) => {
                    return (
                        finish(cpic_leg, Err(error), body(vec![], 0), Source::Cpic),
                        0,
                    );
                }
            };
            lookup = Some(status::source(Source::Cpic, cpic_leg.finish(), None));
            chemical
        }
        _ => None,
    };
    let reply = clinpgx::search(&leg, query, chemical.as_ref()).map(|rows| {
        refusals = rows.refusals;
        problems = rows.problems;
        total = rows.value.len() as u64;
        let items: Vec<_> = rows
            .value
            .into_iter()
            .skip(query.offset() as usize)
            .take(query.limit() as usize)
            .collect();
        consumed = items.len() as u32;
        body(items, total)
    });
    let answered = reply.is_ok();
    let mut out = finish(leg, reply, body(vec![], 0), query.source().source());
    out.sources.splice(0..0, lookup);
    out.include_refusals(refusals);
    if answered {
        super::clinpgx_identity::collection_status(&mut out, total);
        if out.status() == Status::Absent {
            out.body = PgxDiscovery::into_reply(query.clone(), None);
        }
    }
    status::append(&mut out.problems, problems);
    (out, consumed)
}
