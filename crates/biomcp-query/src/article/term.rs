use crate::{Ctx, Outcome, gene};

use biomcp_fetch::{Deadline, RequestError};
use biomcp_types::{ArticleSearch, ArticleSource, Request, Source, StepKind};
use biomcp_types::{GeneInput, GeneResolution};
pub(super) struct Resolved {
    pub names: Vec<String>,
    pub symbol: Option<String>,
    pub entrez: Option<biodata::NcbiGeneId>,
}

fn word_source(source: ArticleSource) -> Option<Source> {
    match source {
        ArticleSource::Europepmc => Some(Source::EuropePmc),
        ArticleSource::Litsense => Some(Source::LitSense),
        ArticleSource::SemanticScholar => Some(Source::SemanticScholar),
        ArticleSource::Pubmed | ArticleSource::Litvar | ArticleSource::Pubtator => None,
    }
}

fn word_sources(cx: &Ctx<'_>, query: &ArticleSearch) -> Vec<Source> {
    if !query.gene().is_some_and(GeneInput::is_number) {
        return Vec::new();
    }
    query
        .sources()
        .iter()
        .copied()
        .filter_map(word_source)
        .filter(|source| !cx.fetch.disabled(*source))
        .collect()
}

/// Resolve gene identity only for search providers that consume the checked join.
pub(super) fn search<'a>(
    cx: &Ctx<'a>,
    query: &ArticleSearch,
    deadline: &mut Deadline<'a>,
    out: &mut Outcome,
) -> Result<Option<Resolved>, RequestError> {
    if query.sources().contains(&ArticleSource::Pubmed)
        || query.sources().contains(&ArticleSource::Litvar)
        || query.sources().contains(&ArticleSource::Pubtator)
            && !cx.fetch.disabled(Source::PubTator)
        || !word_sources(cx, query).is_empty()
    {
        return resolve(cx, query, deadline, out);
    }
    Ok(Some(Resolved {
        names: Vec::new(),
        symbol: None,
        entrez: None,
    }))
}

fn finish_absent(
    cx: &Ctx<'_>,
    query: &ArticleSearch,
    input: &GeneInput,
    words: &[Source],
    resolved: &GeneResolution,
    out: &mut Outcome,
) {
    if query.sources().contains(&ArticleSource::Pubtator) && !cx.fetch.disabled(Source::PubTator) {
        let mut source =
            biomcp_adapters::registry::outcome(Source::PubTator, biomcp_types::SourceStatus::Ok);
        biomcp_adapters::pubtator::gene_scope(&mut source);
        out.sources.push(source);
    }
    gene::number::skip_absent(out, words, input, resolved);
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
    let words = word_sources(cx, query);
    let Some(resolved) = gene::number::lookup_identity(cx, input, &words, deadline, out)? else {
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
            gene::number::skip_ambiguous(out, &words, input);
            Ok(None)
        }
        other => {
            finish_absent(cx, query, input, &words, &other, out);
            Ok(None)
        }
    }
}

/// Offer the search for each other gene that the typed name may mean. A stored page was read
/// without the name, so the name is looked up for it here.
pub(super) fn offer_others<'a>(
    cx: &Ctx<'a>,
    query: &ArticleSearch,
    deadline: &mut Deadline<'a>,
    out: &mut Outcome,
) {
    let Some(input @ GeneInput::Text(name)) = query.gene() else {
        return;
    };
    let marked = name.as_str().chars().any(|c| !c.is_alphanumeric());
    if out.other_genes.is_empty() && marked && out.status() == biomcp_types::Status::Complete {
        let mut aside = crate::status::empty(out.body.clone());
        if gene::get::search_identity(cx, input, deadline, &mut aside).is_ok() {
            out.other_genes = aside.other_genes;
        }
    }
    let found = gene::found(out);
    gene::offer_others(out, biodata::text!("/query/gene"), found, |_, gene| {
        let other = query.with_gene(GeneInput::Text(gene)).page(0, None);
        crate::next::Step::run(
            StepKind::Disambiguate,
            &super::next::search_sources(&other),
            Request::SearchArticle(other),
            cx.fresh,
        )
    });
}
