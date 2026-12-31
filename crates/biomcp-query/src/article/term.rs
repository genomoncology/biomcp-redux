use crate::{Ctx, Outcome, gene};

use biomcp_fetch::{Deadline, RequestError};
use biomcp_types::{ArticleSearch, Reason, Request, Source, SourceStatus, StepKind};
use biomcp_types::{GeneInput, GeneResolution};
pub(super) struct Resolved {
    pub names: Vec<String>,
    pub symbol: Option<String>,
    pub entrez: Option<biodata::NcbiGeneId>,
}

fn gene_number(input: &GeneInput) -> bool {
    !matches!(input, GeneInput::Text(_))
}

fn europepmc_needs_lookup(cx: &Ctx<'_>, query: &ArticleSearch) -> bool {
    query
        .sources()
        .contains(&biomcp_types::ArticleSource::Europepmc)
        && !cx.fetch.disabled(Source::EuropePmc)
        && query.gene().is_some_and(gene_number)
}

fn skip_europepmc(out: &mut Outcome, reason: Reason, message: String) {
    let mut source =
        biomcp_adapters::registry::outcome(Source::EuropePmc, SourceStatus::Skipped(Some(reason)));
    source.guide(message);
    out.sources.push(source);
}

/// Resolve gene identity only for search providers that consume the checked join.
pub(super) fn search<'a>(
    cx: &Ctx<'a>,
    query: &ArticleSearch,
    deadline: &mut Deadline<'a>,
    out: &mut Outcome,
) -> Result<Option<Resolved>, RequestError> {
    if query
        .sources()
        .contains(&biomcp_types::ArticleSource::Pubmed)
        || query
            .sources()
            .contains(&biomcp_types::ArticleSource::Litvar)
        || query
            .sources()
            .contains(&biomcp_types::ArticleSource::Pubtator)
            && !cx.fetch.disabled(biomcp_types::Source::PubTator)
        || europepmc_needs_lookup(cx, query)
    {
        return resolve(cx, query, deadline, out);
    }
    Ok(Some(Resolved {
        names: Vec::new(),
        symbol: None,
        entrez: None,
    }))
}
fn lookup_identity<'a>(
    cx: &Ctx<'a>,
    input: &GeneInput,
    europepmc: bool,
    deadline: &mut Deadline<'a>,
    out: &mut Outcome,
) -> Result<Option<GeneResolution>, RequestError> {
    match gene::get::search_identity(cx, input, deadline, out) {
        Ok(Some(resolved)) => Ok(Some(resolved)),
        Ok(None) => {
            if europepmc {
                skip_europepmc(
                    out,
                    Reason::NoJoinId,
                    format!("HGNC could not look up {input}, so Europe PMC was not searched."),
                );
            }
            Ok(None)
        }
        Err(error) => {
            if europepmc {
                let message = if crate::status::reason(error) == Some(Reason::Disabled) {
                    format!(
                        "HGNC is disabled, so {input} could not be looked up and Europe PMC was not searched."
                    )
                } else {
                    format!("HGNC could not look up {input}, so Europe PMC was not searched.")
                };
                skip_europepmc(out, Reason::NoJoinId, message);
            }
            Err(error)
        }
    }
}

fn finish_absent(
    cx: &Ctx<'_>,
    query: &ArticleSearch,
    input: &GeneInput,
    europepmc: bool,
    resolved: &GeneResolution,
    out: &mut Outcome,
) {
    if query
        .sources()
        .contains(&biomcp_types::ArticleSource::Pubtator)
        && !cx.fetch.disabled(Source::PubTator)
    {
        let mut source =
            biomcp_adapters::registry::outcome(Source::PubTator, biomcp_types::SourceStatus::Ok);
        biomcp_adapters::pubtator::gene_scope(&mut source);
        out.sources.push(source);
    }
    if europepmc {
        let reason = if matches!(resolved, GeneResolution::NotFound {}) {
            Reason::NotFound
        } else {
            Reason::NoJoinId
        };
        skip_europepmc(
            out,
            reason,
            format!("HGNC has no current gene for {input}, so Europe PMC was not searched."),
        );
    }
    crate::status::item(out, false, false, false);
}

pub(super) fn resolve<'a>(
    cx: &Ctx<'a>,
    query: &ArticleSearch,
    deadline: &mut Deadline<'a>,
    out: &mut Outcome,
) -> Result<Option<Resolved>, RequestError> {
    let Some(input) = query.gene() else {
        return Ok(Some(Resolved {
            names: Vec::new(),
            symbol: None,
            entrez: None,
        }));
    };
    let europepmc = europepmc_needs_lookup(cx, query);
    let Some(resolved) = lookup_identity(cx, input, europepmc, deadline, out)? else {
        return Ok(None);
    };
    match resolved {
        GeneResolution::Resolved { gene, .. } => {
            // PubMed is searched for the approved symbol alone, as trial search does, so an
            // alias such as HER2 finds the same papers as ERBB2 (1405).
            let symbol = gene.symbol.to_string();
            if let GeneInput::Text(text) = input
                && !text.as_str().eq_ignore_ascii_case(&symbol)
                && let Some(source) = out.sources.last_mut()
                && source.source == Source::Hgnc
            {
                source.guide(format!(
                    "\"{text}\" was searched as {symbol}, its HGNC approved symbol.",
                    text = text.as_str()
                ));
            }
            Ok(Some(Resolved {
                names: vec![symbol.clone()],
                symbol: Some(symbol),
                entrez: gene.entrez_id,
            }))
        }
        GeneResolution::Ambiguous { candidates } => {
            for candidate in candidates.iter().take(5) {
                let checked = query.with_gene(GeneInput::HgncId(candidate.gene.hgnc_id));
                out.next.push(crate::next::Step::run(
                    StepKind::Disambiguate,
                    &super::next::search_sources(&checked),
                    Request::SearchArticle(checked),
                    cx.fresh,
                ));
            }
            if europepmc {
                skip_europepmc(
                    out,
                    Reason::NoJoinId,
                    format!(
                        "HGNC matched more than one gene for {input}, so Europe PMC was not searched."
                    ),
                );
                crate::status::item(out, true, false, true);
            }
            Ok(None)
        }
        other => {
            finish_absent(cx, query, input, europepmc, &other, out);
            Ok(None)
        }
    }
}
