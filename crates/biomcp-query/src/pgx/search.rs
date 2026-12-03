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
        PgxSource::Cpic => pairs(leg, query),
        PgxSource::Clinpgx => clinical(cx, deadline, leg, query),
    };
    out.next = next::steps_with(&Request::SearchPgx(query.clone()), &mut out, Some(consumed));
    command.finish(deadline.remaining());
    out
}

fn header(query: &PgxSearch) -> PgxSearchHeader {
    PgxSearchHeader {
        source: query.source(),
        drug: query.drug().cloned(),
        variant: query.variant().copied(),
    }
}

fn pairs(leg: Leg<'_>, query: &PgxSearch) -> (Outcome, u32) {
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
    (out, consumed)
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
