use crate::{Action, Outcome};

use biomcp_types::{ArticleGet, ArticleResolution, ReplyData, Request, Status, StepKind};
use biomcp_types::{ArticleInput, Source};
pub(super) fn get(query: &ArticleGet, out: &mut Outcome) {
    if matches!(out.status(), Status::Failed | Status::Partial) {
        out.next.push(crate::next::Step::run(
            StepKind::Fresh,
            &get_sources(query),
            Request::GetArticle(query.clone()),
            true,
        ));
    }
    let ReplyData::ArticleCards {
        body: Some(cards), ..
    } = &out.body
    else {
        return;
    };
    for item in &cards.items {
        let Some(ArticleResolution::Resolved { card, .. }) = &item.answer else {
            continue;
        };
        pdf(item, &mut out.next, &mut out.problems);
        let input = card.identity.pmid().map(ArticleInput::Pmid).or_else(|| {
            card.identity
                .europepmc_id()
                .cloned()
                .map(ArticleInput::EuropePmc)
        });
        let Some(input) = input else {
            continue;
        };
        if missing_license_outline(item) {
            abstract_step(input.clone(), &mut out.next);
        }
        if !item.more.is_empty() {
            let words = item
                .more
                .iter()
                .filter_map(|s| {
                    crate::next::checked(s.to_string().parse(), Source::PubMed, &mut out.problems)
                })
                .collect();
            if let Some(query) = crate::next::checked(
                ArticleGet::with_sections(vec![input].into(), words),
                biomcp_types::Source::PubMed,
                &mut out.problems,
            ) {
                push(
                    &mut out.next,
                    StepKind::Section,
                    &get_sources(&query),
                    Request::GetArticle(query),
                );
            }
        }
        let Some(id) = card.identity.pmid() else {
            continue;
        };
        push(
            &mut out.next,
            StepKind::Disambiguate,
            &[Source::Icite],
            Request::ArticleCitations(biomcp_types::ArticleEdges::new(id)),
        );

        push(
            &mut out.next,
            StepKind::Disambiguate,
            &[Source::SemanticScholar],
            Request::ArticleCitations(
                biomcp_types::ArticleEdges::new(id)
                    .sourced(biomcp_types::EdgeSource::SemanticScholar),
            ),
        );
        push(
            &mut out.next,
            StepKind::Disambiguate,
            &[Source::SemanticScholar],
            Request::ArticleRecommend(biomcp_types::ArticleRecommend::new(ArticleInput::Pmid(id))),
        );
    }
}
/// The common finish step filters disabled providers before applying the five-call limit.
pub(super) fn trial_results(id: biodata::NctId, next: &mut Vec<crate::next::Step>) {
    use biomcp_types::{TrialGet, TrialSection};
    next.push(crate::next::Step::run(
        StepKind::Section,
        &[Source::ClinicalTrialsGov],
        Request::GetTrial(TrialGet::single(id, Some(TrialSection::Results), 10)),
        false,
    ));
}

fn missing_license_outline(item: &biomcp_types::ArticleCardItem) -> bool {
    item.sections.as_ref().is_some_and(|sections| {
        matches!(
            sections.fulltext,
            Some(biomcp_types::Section::Unavailable {
                source: Source::PmcOa,
                reason: biomcp_types::Reason::NotStated,
            })
        ) || matches!(
            sections.supplements,
            Some(biomcp_types::Section::Unavailable {
                source: Source::PmcOa,
                reason: biomcp_types::Reason::NotStated,
            })
        )
    })
}
fn pdf(
    item: &biomcp_types::ArticleCardItem,
    next: &mut Vec<crate::next::Step>,
    problems: &mut Vec<biomcp_types::Problem>,
) {
    let Some(ArticleResolution::Resolved { card, .. }) = &item.answer else {
        return;
    };
    if item.sections.as_ref().is_some_and(|s| {
        matches!(
            s.fulltext,
            Some(
                biomcp_types::Section::NotApplicable
                    | biomcp_types::Section::Unavailable {
                        reason: biomcp_types::Reason::NotOpen,
                        ..
                    }
            )
        )
    }) && let Some(input) = card
        .identity
        .pmid()
        .map(ArticleInput::Pmid)
        .or_else(|| card.identity.doi().cloned().map(ArticleInput::Doi))
        && let Some(query) = crate::next::checked(
            ArticleGet::with_sections(
                vec![input].into(),
                vec![biomcp_types::ArticleSectionWord::Pdf].into(),
            ),
            biomcp_types::Source::PubMed,
            problems,
        )
    {
        push(
            next,
            StepKind::Section,
            &get_sources(&query),
            Request::GetArticle(query),
        );
    }
}

fn push(next: &mut Vec<crate::next::Step>, kind: StepKind, sources: &[Source], request: Request) {
    let step = crate::next::Step::run(kind, sources, request, false);
    if next.len() < 5 && !next.contains(&step) {
        next.push(step);
    }
}

/// Offer the same selectors on PubMed when the selected Europe PMC search fails.
pub(super) fn pubmed_alternative(
    cx: &crate::Ctx<'_>,
    query: &biomcp_types::ArticleSearch,
    out: &mut Outcome,
) {
    use biomcp_types::ArticleSource;
    if query.sources().contains(&ArticleSource::Europepmc)
        && !query.sources().contains(&ArticleSource::Pubmed)
        && !cx.fetch.disabled(Source::PubMed)
        && out
            .sources
            .iter()
            .any(|source| source.source == Source::EuropePmc && source.retryable())
    {
        out.next.insert(
            0,
            crate::next::Step::new(
                StepKind::Restart,
                &[Source::PubMed],
                Action::PubmedSearch(query.with_source(ArticleSource::Pubmed)),
            ),
        );
    }
}

const EMPTY_PUBMED_EUROPEPMC_NOTICE: &str =
    "PubMed found no matches; Europe PMC also searches the full text of open articles.";

fn empty_pubmed_europepmc(
    cx: &crate::Ctx<'_>,
    query: &biomcp_types::ArticleSearch,
    total: u64,
    sources: &[biomcp_types::SourceOutcome],
) -> bool {
    total == 0
        && query
            .sources()
            .contains(&biomcp_types::ArticleSource::Pubmed)
        && !query
            .sources()
            .contains(&biomcp_types::ArticleSource::Europepmc)
        && !query.has_pubmed_field_tag()
        && !cx.fetch.disabled(Source::EuropePmc)
        && sources.iter().any(|source| {
            source.source == Source::PubMed
                && matches!(
                    source.state,
                    biomcp_types::SourceState::Ok | biomcp_types::SourceState::Stale
                )
                && source.count == Some(0)
        })
}

/// The title and abstract search offered when PubMed left typed words out or did not find them.
fn strict_offer(
    query: &biomcp_types::ArticleSearch,
    sources: &[biomcp_types::SourceOutcome],
) -> Option<biomcp_types::ArticleSearch> {
    if biomcp_adapters::pubmed::has_unmatched_hyphen(sources)
        || !sources.iter().any(|source| {
            source.notices.iter().any(|notice| match notice {
                biomcp_types::SourceNotice::NotFoundWords { .. } => true,
                biomcp_types::SourceNotice::PubmedWarning { name, phrases } => {
                    matches!(name.as_str(), "quotedphrasesnotfound" | "phrasesignored")
                        && !phrases.is_empty()
                }
                _ => false,
            })
        })
    {
        return None;
    }
    query.strict_pubmed()
}

/// One sentence beside the offered title and abstract search, when PubMed's own translation of
/// the typed words reads an OR or a NOT between them that the offered search does not hold: the
/// two searches then ask different things. Only for a term that is the typed words and nothing
/// else, so an OR of our own between a drug's names is never taken for a typed one.
pub(super) fn operators_note(
    query: &biomcp_types::ArticleSearch,
    term: &str,
    read_or: bool,
    read_not: bool,
    pubmed: &biomcp_types::SourceOutcome,
) -> Option<&'static str> {
    if term != query.words() {
        return None;
    }
    let offered = strict_offer(query, std::slice::from_ref(pubmed))?.words();
    let holds = |operator: &str| offered.split_whitespace().any(|word| word == operator);
    match (read_or && !holds("OR"), read_not && !holds("NOT")) {
        (true, true) => Some(
            "PubMed read OR and NOT between the words of this search; the offered PubMed search asks for the words on both sides of each.",
        ),
        (true, false) => Some(
            "PubMed read OR between the words of this search and found papers with the words on either side; the offered PubMed search asks for the words on both sides.",
        ),
        (false, true) => Some(
            "PubMed read NOT between the words of this search and left out papers with the words after it; the offered PubMed search asks for those words too.",
        ),
        (false, false) => None,
    }
}

/// A short complete pool offers caller-controlled alternatives without running them.
pub(super) fn search(
    cx: &crate::Ctx<'_>,
    query: &biomcp_types::ArticleSearch,
    total: u64,
    partial: bool,
    out: &mut Outcome,
) {
    let unmatched_hyphen = biomcp_adapters::pubmed::has_unmatched_hyphen(&out.sources);
    let empty_pubmed = empty_pubmed_europepmc(cx, query, total, &out.sources);
    if (empty_pubmed || (unmatched_hyphen && !query.has_pubmed_field_tag()))
        && !query
            .sources()
            .contains(&biomcp_types::ArticleSource::Europepmc)
    {
        push(
            &mut out.next,
            StepKind::Disambiguate,
            &[Source::EuropePmc],
            Request::SearchArticle(query.with_source(biomcp_types::ArticleSource::Europepmc)),
        );
    }
    if empty_pubmed
        && !unmatched_hyphen
        && let Some(pubmed) = out
            .sources
            .iter_mut()
            .find(|source| source.source == Source::PubMed)
    {
        pubmed.guide(EMPTY_PUBMED_EUROPEPMC_NOTICE);
    }
    if unmatched_hyphen && let Some(broader) = query.without_hyphenated_name_numbers() {
        push(
            &mut out.next,
            StepKind::Disambiguate,
            &search_sources(&broader),
            Request::SearchArticle(broader),
        );
    }
    if let Some(strict) = strict_offer(query, &out.sources) {
        out.next.insert(
            0,
            crate::next::Step::new(
                StepKind::Disambiguate,
                &[Source::PubMed],
                Action::PubmedSearch(strict),
            ),
        );
    }
    if !partial && total < u64::from(query.limit()) {
        out.next.extend(query.term_drops().into_iter().map(|query| {
            crate::next::Step::run(
                StepKind::Disambiguate,
                &search_sources(&query),
                Request::SearchArticle(query),
                false,
            )
        }));
        if let Some(broader) = query.without_variant() {
            push(
                &mut out.next,
                StepKind::Disambiguate,
                &search_sources(&broader),
                Request::SearchArticle(broader),
            );
        }
    }
    variant_step(query, out);
}

fn variant_step(search: &biomcp_types::ArticleSearch, out: &mut Outcome) {
    if search.sources() == [biomcp_types::ArticleSource::Pubmed]
        && search.gene().is_some()
        && search.variant().is_some()
    {
        out.next.push(crate::next::Step::run(
            StepKind::Disambiguate,
            &[Source::PubMed, Source::LitVar],
            Request::SearchArticle(search.with_litvar()),
            false,
        ));
    }
}

/// Existing source-given author identities survive ordinary pool paging.
pub(super) fn authors(out: &mut Outcome) {
    let items = match &out.body {
        ReplyData::ArticlePage {
            body: Some(page), ..
        } => page.items.as_ref(),
        ReplyData::ArticleEdgePage {
            body: Some(page), ..
        } => page.items.as_ref(),
        ReplyData::ArticleRecommendations {
            body: Some(page), ..
        } => page.items.as_ref(),
        _ => return,
    };
    for id in items
        .iter()
        .filter_map(|row| row.header.as_ref())
        .filter_map(|header| header.first_author_id.as_ref())
    {
        let step = crate::next::Step::run(
            StepKind::Pivot,
            &[Source::SemanticScholar],
            Request::GetAuthor(biomcp_types::AuthorGet::one(
                biodata::AuthorId::SemanticScholar(id.clone()),
            )),
            false,
        );
        if !out.next.contains(&step) {
            out.next.push(step);
        }
    }
}

/// Unsearchable bodies still permit an explicit abstract read.
pub(super) fn text(query: &biomcp_types::ArticleText, out: &mut Outcome) {
    let ReplyData::ArticleTextResult {
        body: Some(body), ..
    } = &out.body
    else {
        return;
    };
    let missing_license = matches!(
        body.content,
        biomcp_types::Section::Unavailable {
            source: Source::PmcOa,
            reason: biomcp_types::Reason::NotStated,
        }
    );
    if !matches!(body.content, biomcp_types::Section::Data { .. }) {
        abstract_step(query.input().clone(), &mut out.next);
    }
    if missing_license && let Some(term) = query.find() {
        push(
            &mut out.next,
            StepKind::Disambiguate,
            &[Source::LitSense],
            Request::SearchArticle(biomcp_types::ArticleSearch::for_sentence(term.clone())),
        );
    }
}

pub(super) fn abstract_step(input: ArticleInput, next: &mut Vec<crate::next::Step>) {
    let get = ArticleGet::single(input);
    push(
        next,
        StepKind::Disambiguate,
        &get_sources(&get),
        Request::GetArticle(get),
    );
}

/// Native abstract provider plus explicitly requested section providers.
pub(crate) fn get_sources(query: &ArticleGet) -> Vec<Source> {
    use biomcp_types::ArticleSectionWord as Section;
    let mut sources = query
        .input()
        .iter()
        .map(|input| match input {
            ArticleInput::EuropePmc(_) => Source::EuropePmc,
            _ => Source::PubMed,
        })
        .collect::<Vec<_>>();
    for section in query.sections() {
        match section {
            Section::Annotations => {
                sources.extend(biomcp_types::ArticleSection::Annotations.sources())
            }
            Section::Citations => sources.extend(biomcp_types::ArticleSection::Citations.sources()),
            Section::Tldr | Section::Pdf => {
                sources.extend(biomcp_types::ArticleSection::Tldr.sources())
            }
            Section::Supplements => {
                sources.extend(biomcp_types::ArticleSection::Supplements.sources())
            }
            Section::Fulltext => sources.extend(query.input().iter().map(|input| match input {
                ArticleInput::EuropePmc(_) => Source::EuropePmc,
                _ => Source::PmcOa,
            })),
            Section::All => sources.extend(
                [
                    biomcp_types::ArticleSection::Annotations,
                    biomcp_types::ArticleSection::Citations,
                    biomcp_types::ArticleSection::Tldr,
                    biomcp_types::ArticleSection::Supplements,
                ]
                .into_iter()
                .flat_map(biomcp_types::ArticleSection::sources),
            ),
            _ => {}
        }
    }
    sources
}
pub(crate) fn text_sources(input: &ArticleInput) -> Vec<Source> {
    match input {
        ArticleInput::EuropePmc(_) => vec![Source::EuropePmc],
        ArticleInput::Pmid(_) => vec![Source::PubMed, Source::PmcOa],
        _ => vec![Source::PmcOa],
    }
}
pub(crate) fn evidence_sources(query: &biomcp_types::ArticleEvidence) -> Vec<Source> {
    let mut sources = vec![Source::SemanticScholar];
    if !matches!(query.cited(), ArticleInput::Doi(_))
        || query.fulltext() && !matches!(query.citing(), ArticleInput::Pmcid(_))
    {
        sources.push(Source::PubMed);
    }
    if query.fulltext() {
        sources.push(Source::PmcOa);
    }
    sources
}
pub(crate) fn edge_source(query: &biomcp_types::ArticleEdges) -> Source {
    match query.source() {
        biomcp_types::EdgeSource::Icite => Source::Icite,
        biomcp_types::EdgeSource::SemanticScholar => Source::SemanticScholar,
    }
}
pub(crate) fn search_sources(query: &biomcp_types::ArticleSearch) -> Vec<Source> {
    query
        .sources()
        .iter()
        .map(|source| match source {
            biomcp_types::ArticleSource::Pubmed => Source::PubMed,
            biomcp_types::ArticleSource::Europepmc => Source::EuropePmc,
            biomcp_types::ArticleSource::Litvar => Source::LitVar,
            biomcp_types::ArticleSource::SemanticScholar => Source::SemanticScholar,
            biomcp_types::ArticleSource::Litsense => Source::LitSense,
            biomcp_types::ArticleSource::Pubtator => Source::PubTator,
        })
        .collect()
}
