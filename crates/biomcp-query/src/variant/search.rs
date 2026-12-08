//! Declared variant searches keep native candidates, totals and page selectors.
use crate::{Ctx, Outcome, status};
use biomcp_types::Paged;
use biomcp_types::ReplyBody;
use biomcp_types::VariantSearchExclusionReason as ExclusionReason;

use biomcp_adapters::{clinvar, hgnc, myvariant};
use biomcp_types::{
    PageInfo, ReplyData, Request, Source, SourceOutcome, StepKind, VariantGet, VariantPage,
    VariantResolver, VariantSearch,
};
const PROTEIN_COMPONENT: &str = myvariant::components::SNPEFF.name;
/// Discover one source-native page; a zero result remains distinct from a failed source.
pub(crate) fn discover(cx: &Ctx<'_>, query: &VariantSearch) -> Outcome {
    let command = cx.fetch.command_deadline(cx.budget);
    let mut deadline = command.deadline();
    let out = search_gene_names(cx, query, &mut deadline);
    command.finish(deadline.remaining());
    out
}

/// A gene the source finds nothing for, such as the alias HER2, is searched again under the
/// approved symbol HGNC gives it, as `get gene` resolves it, and the reply says so. An alias
/// HGNC gives to several genes, such as MLL2, is `partial` with one search per candidate.
pub(super) fn search_gene_names<'a>(
    cx: &Ctx<'a>,
    query: &VariantSearch,
    deadline: &mut biomcp_fetch::Deadline<'a>,
) -> Outcome {
    let out = search(cx, query, deadline);
    let Some(gene) = query.gene() else {
        return out;
    };
    if out.page.as_ref().is_none_or(|page| page.total != 0) || cx.fetch.disabled(Source::Hgnc) {
        return out;
    }
    let leg = cx.fetch.leg(&hgnc::SPEC, *deadline).fresh(cx.fresh);
    let started = leg.remaining();
    let named = crate::gene::named_genes(&leg, gene.as_str());
    *deadline = deadline.after_stage(started.saturating_sub(leg.remaining()));
    let failed = named.as_ref().err().copied();
    let mut source = status::source(Source::Hgnc, leg.finish(), failed);
    let genes = named.map(|named| named.value).unwrap_or_default();
    let approved = match genes.as_slice() {
        [(found, _)] if !found.symbol.as_str().eq_ignore_ascii_case(gene.as_str()) => {
            found.symbol.clone()
        }
        [_, _, ..] => return several_genes(cx, query, out, &genes, source),
        // The answer stands for the gene as typed; only HGNC's other name for it is unknown.
        _ => {
            let known = !genes.is_empty();
            return unchecked(out, gene.as_str(), source, failed.is_some(), known);
        }
    };
    if let Some(note) = crate::gene::named_note(gene.as_str(), &genes) {
        source.guide(note);
    }
    let mut again = search(cx, &query.clone().with_gene(approved), deadline);
    again.sources.insert(0, source);
    again
}

/// A zero under a gene HGNC could not be read for is not settled: the typed gene may be an alias.
/// A zero under a name HGNC does not know says so, so the zero is not read as the gene's.
fn unchecked(
    out: Outcome,
    gene: &str,
    mut source: SourceOutcome,
    failed: bool,
    known: bool,
) -> Outcome {
    let mut out = crate::gene::unchecked_name(out, gene, failed);
    if failed {
        out.sources.insert(0, source);
        status::item(&mut out, true, false, true);
    } else if !known {
        source.guide(format!(
            "HGNC names no current gene {gene}; this answer is for {gene} as typed."
        ));
        out.sources.insert(0, source);
    }
    out
}

/// Search nothing under a guess: name each HGNC candidate and offer the same search for it.
fn several_genes(
    cx: &Ctx<'_>,
    query: &VariantSearch,
    mut out: Outcome,
    genes: &[(biodata::Gene, biomcp_types::Match)],
    mut source: SourceOutcome,
) -> Outcome {
    let typed = query.gene().map_or("", |gene| gene.as_str());
    let symbols: Vec<&str> = genes.iter().map(|(gene, _)| gene.symbol.as_str()).collect();
    source.guide(format!(
        "{typed} names {} HGNC genes: {}; this search found nothing under {typed} as typed \
         and was not run under any of them. Search again with one.",
        symbols.len(),
        symbols.join(", ")
    ));
    let provider = if query.uses_clinvar_selector() {
        Source::ClinVar
    } else {
        Source::MyVariant
    };
    let steps = genes.iter().map(|(gene, _)| {
        crate::next::Step::run(
            StepKind::Disambiguate,
            &[provider],
            Request::SearchVariant(query.clone().with_gene(gene.symbol.clone())),
            cx.fresh,
        )
    });
    out.next.splice(0..0, steps);
    out.sources.insert(0, source);
    status::item(&mut out, true, false, true);
    status::missing(&mut out, biodata::text!("/query/gene"), Source::Hgnc, None);
    out
}

fn search<'a>(
    cx: &Ctx<'a>,
    query: &VariantSearch,
    deadline: &mut biomcp_fetch::Deadline<'a>,
) -> Outcome {
    if query.raw_query()
        && !cx.fetch.disabled(Source::MyVariant)
        && myvariant::components::restricted(cx.fetch)
    {
        return policy_error();
    }
    let query = &query.clone().with_myvariant_build();
    let spec = if query.uses_clinvar_selector() {
        &clinvar::SPEC
    } else {
        &myvariant::SPEC
    };
    let leg = cx.fetch.leg(spec, *deadline).fresh(cx.fresh);
    let started = leg.remaining();
    let terms = component_terms("clinvar", query.uses_clinvar_filters());
    let source_query = query.source_query();
    let selector_terms = component_terms(PROTEIN_COMPONENT, query.uses_protein_selector());
    let reply = match (&terms, &selector_terms) {
        (Ok(_), Ok(_)) => fetch_page(cx, &leg, query, &source_query, *deadline),
        (Err(error), _) | (_, Err(error)) => Err(*error),
    };
    let terms = terms.ok().flatten();
    let selector_terms = selector_terms.ok().flatten();
    let error = reply.as_ref().err().copied();
    *deadline = deadline.after_stage(started.saturating_sub(leg.remaining()));
    let source = status::source(spec.source, leg.finish(), error);
    let mut out = crate::status::finish(
        [crate::status::item_status(false, true, false)],
        crate::status::Parts {
            dropped: false,
            body: (VariantPage {
                selector_terms: selector_terms.clone(),
                filter_terms: terms.clone(),
                source_query: source_query.clone(),
                build: query.build(),
                excluded: None,
                items: Box::default(),
            })
            .with_query(query.clone()),
            page: None,
            sources: vec![source],
            problems: Vec::new(),
            next: Vec::new(),
            local: error.and_then(status::local),
        },
    );
    if let Ok(reply) = reply {
        out.include_refusals(reply.rows.refusals);
        out.sources.extend(reply.reference_source);
        let returned = reply.rows.value.len() as u32;
        out.next = next(
            query,
            &reply.rows.value,
            reply.consumed,
            reply.total,
            &mut out.problems,
        );
        describe_search(query, spec.source, reply.total, &mut out);
        out.page = Some(PageInfo {
            offset: query.offset(),
            returned,
            total: reply.total,
            pool: None,
            truncated: (reply.total > u64::from(VariantSearch::MAX_RESULTS)).then_some(true),
        });
        out.problems.extend(reply.rows.problems);
        out.body = (VariantPage {
            selector_terms,
            filter_terms: terms,
            source_query,
            build: query.build(),
            excluded: reply.excluded,
            items: reply.rows.value.into(),
        })
        .with_query(query.clone());
    }
    status::search(&mut out);
    out
}

fn describe_search(query: &VariantSearch, source: Source, total: u64, out: &mut Outcome) {
    if source == Source::ClinVar {
        if let Some(source) = out.sources.first_mut() {
            source.count = Some(total);
            if total == 0 {
                source.guide("ClinVar reported zero records for this search.");
            }
        }
        return;
    }
    if source != Source::MyVariant || total != 0 {
        return;
    }
    let Some(query) = query.structured_protein_search() else {
        return;
    };
    if let Some(source) = out.sources.first_mut() {
        source.guide("MyVariant found no records for this raw query. Search by gene and protein to query those annotation fields.");
    }
    out.next.push(crate::next::Step::run(
        StepKind::Configure,
        &[Source::MyVariant],
        Request::SearchVariant(query),
        false,
    ));
}
fn fetch_page(
    cx: &Ctx<'_>,
    leg: &biomcp_fetch::Leg<'_>,
    query: &VariantSearch,
    source_query: &str,
    deadline: biomcp_fetch::Deadline<'_>,
) -> Result<SearchPage, biomcp_fetch::RequestError> {
    if query.uses_clinvar_selector() {
        return clinvar::search(leg, query).map(|page| SearchPage {
            reference_source: None,
            excluded: exclusions(page.excluded, ExclusionReason::ProteinUnconfirmed),
            total: page.total,
            consumed: page.consumed,
            rows: page.rows,
        });
    }
    if (query.uses_clinvar_filters() && myvariant::components::disabled(cx.fetch, "clinvar"))
        || (query.uses_protein_selector()
            && myvariant::components::disabled(cx.fetch, PROTEIN_COMPONENT))
    {
        return Err(biomcp_fetch::SourceError::disabled(Source::MyVariant).into());
    }
    let reference = cx.fetch.leg(&clinvar::SPEC, deadline).fresh(cx.fresh);
    let page = myvariant::search(leg, query, source_query, &reference)?;
    let report = reference.finish();
    let reference_source = (!report.replies.is_empty() || page.reference_error.is_some())
        .then(|| status::source(Source::ClinVar, report, page.reference_error));
    Ok(SearchPage {
        reference_source,
        excluded: exclusions(page.excluded, ExclusionReason::ReferenceUnconfirmed),
        total: page.total,
        consumed: page.consumed,
        rows: page.rows,
    })
}
fn exclusions(
    count: u32,
    reason: ExclusionReason,
) -> Option<biomcp_types::VariantSearchExclusions> {
    (count > 0).then_some(biomcp_types::VariantSearchExclusions { count, reason })
}
struct SearchPage {
    reference_source: Option<biomcp_types::SourceOutcome>,
    excluded: Option<biomcp_types::VariantSearchExclusions>,
    total: u64,
    consumed: u32,
    rows: biomcp_adapters::Mapped<Vec<biomcp_types::VariantHeader>>,
}
fn component_terms(
    name: &str,
    selected: bool,
) -> Result<Option<biomcp_types::ComponentTerms>, biomcp_fetch::RequestError> {
    if !selected {
        return Ok(None);
    }
    let terms =
        myvariant::components::terms(name).ok_or(biomcp_fetch::InputError::Serialization)?;
    Ok(Some(myvariant::components::label(terms)?))
}
fn policy_error() -> Outcome {
    crate::status::finish(
        [crate::status::item_status(false, true, false)],
        crate::status::Parts {
            dropped: false,
            body: ReplyData::Usage(biomcp_types::UsageError::VariantQueryPolicyError),
            page: None,
            sources: Vec::new(),
            problems: Vec::new(),
            next: Vec::new(),
            local: None,
        },
    )
}
fn next(
    query: &VariantSearch,
    rows: &[biomcp_types::VariantHeader],
    consumed: u32,
    total: u64,
    problems: &mut Vec<biomcp_types::Problem>,
) -> Vec<crate::next::Step> {
    let mut next = Vec::new();
    for row in rows {
        if let Some(input) =
            crate::next::checked(row.record.id.as_str().parse(), row.source, problems)
            && let Some(q) = crate::next::checked(
                VariantGet::new(
                    input,
                    VariantResolver::Car,
                    row.identity.representations.iter().find_map(|r| r.build),
                ),
                row.source,
                problems,
            )
        {
            let (q, source) = if query.clinvar_gene_listing() {
                (
                    q.with_sections(Box::new([biomcp_types::VariantSection::Clinvar])),
                    Source::ClinVar,
                )
            } else {
                let source = super::source(&q).source;
                (q, source)
            };
            next.push(crate::next::Step::run(
                StepKind::Disambiguate,
                &[source],
                Request::GetVariant(q),
                false,
            ));
        }
    }
    let offset = query.offset() + consumed;
    if u64::from(offset) < total && offset < VariantSearch::MAX_RESULTS && consumed > 0 {
        next.push(crate::next::Step::run(
            StepKind::Page,
            &[if query.uses_clinvar_selector() {
                Source::ClinVar
            } else {
                Source::MyVariant
            }],
            Request::SearchVariant(query.at_offset(offset)),
            false,
        ));
    }
    next
}
