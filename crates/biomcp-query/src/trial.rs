//! Trial discovery delegates filters, totals and ranking to the named registry.
use biomcp_types::ReplyBody;
mod condition;
mod continuation;
pub mod document;
mod drug_names;
mod drugs;
mod gene_notice;
pub(crate) mod get;
mod nci;
#[cfg(test)]
mod page_tests;
mod portable_continuation;
mod site_count;
mod stages;
mod stages_prep;
mod variant_spellings;
use crate::{Action, Ctx, Outcome, status};

use biomcp_adapters::ctgov;
use biomcp_types::{
    GeneResolution, ReplyData, Request, ResolvedSearch, Source, SourceState, Status, StepKind,
    TrialPage, TrialSearch,
};
/// Every trial search source, in help order.
pub const SOURCES: [biomcp_types::TrialSource; 2] = [
    biomcp_types::TrialSource::Ctgov,
    biomcp_types::TrialSource::Nci,
];
/// The reply schema whose rows a trial search from this source returns.
pub fn reply_schema(source: biomcp_types::TrialSource) -> &'static str {
    use biomcp_types::ResponseBody;
    match source {
        biomcp_types::TrialSource::Ctgov => TrialPage::SCHEMA,
        biomcp_types::TrialSource::Nci => biomcp_types::NciTrialPage::SCHEMA,
    }
}
/// Execute a checked native search without locally screening returned studies.
pub(crate) fn search_bound(cx: &Ctx<'_>, query: &TrialSearch) -> Outcome {
    let mut out = search_named(cx, query);
    let found = matched(&out) != Some(0);
    crate::gene::offer_others(&mut out, biodata::text!("/query/gene"), found, |_, gene| {
        let gene = biomcp_types::GeneInput::Text(gene);
        crate::next::Step::run(
            StepKind::Disambiguate,
            &[query.source().source()],
            Request::SearchTrial(query.with_gene(gene)),
            cx.fresh,
        )
    });
    out
}

/// The registry's count of matched trials, whichever list answers in place of their rows.
fn matched(out: &Outcome) -> Option<u64> {
    let ReplyData::TrialPage {
        body: Some(body), ..
    } = &out.body
    else {
        return None;
    };
    let drugs = body.drugs.as_ref().map(|list| list.trials_matched);
    drugs
        .or_else(|| Some(body.drug_stages.as_ref()?.trials_matched))
        .or_else(|| Some(body.site_counts.as_ref()?.trials_matched))
        .or_else(|| Some(out.page.as_ref()?.total))
}

fn search_named(cx: &Ctx<'_>, query: &TrialSearch) -> Outcome {
    if query.source() == biomcp_types::TrialSource::Nci {
        return nci::search(cx, query);
    }
    let mut outcome = empty(query);
    if query.offset_too_deep() {
        outcome.body = ReplyData::Usage(biomcp_types::UsageError::offset_too_deep());
        return outcome;
    }
    let command = if !query.drug_stages().is_empty()
        && !query.exact_term()
        && cx.budget >= std::time::Duration::from_secs(20)
    {
        cx.fetch
            .source_command_deadline(&biomcp_adapters::ncit::SPEC, cx.budget)
    } else {
        cx.fetch.command_deadline(cx.budget)
    };
    let mut deadline = command.deadline();
    if query.drugs() || !query.drug_stages().is_empty() {
        // Every page of a drug list or stage summary reads the same trials, so the search itself has no token.
        outcome = search(cx, &query.first_page(), outcome, &mut deadline);
        if query.drugs() {
            drugs::page(query, &mut outcome);
        } else {
            stages::page(query, &mut outcome);
        }
        command.finish(deadline.remaining());
        return outcome;
    }
    match continuation::restore(cx, query, deadline) {
        Ok(Some(saved)) => {
            outcome = search(cx, &saved.query, outcome, &mut deadline);
            if let Err(error) = continuation::retain(cx, saved, &mut outcome, deadline) {
                outcome.local = status::local(error);
                status::item(&mut outcome, false, true, false);
            }
        }
        Ok(None) => continuation::unavailable(query, &mut outcome),
        Err(error) => {
            outcome.local = status::local(error);
            status::item(&mut outcome, false, true, false);
        }
    }
    command.finish(deadline.remaining());
    outcome
}
fn search<'a>(
    cx: &Ctx<'a>,
    query: &TrialSearch,
    mut outcome: Outcome,
    deadline: &mut biomcp_fetch::Deadline<'a>,
) -> Outcome {
    let Some(condition) = condition::resolve(cx, query, &mut outcome, deadline) else {
        return outcome;
    };
    let Some(gene) = gene(cx, query, &mut outcome, deadline) else {
        return outcome;
    };
    let earlier = earlier(&outcome);
    let expanded = drug_names::expand(cx, query, &mut outcome, deadline);
    let stages_prep = (!query.drug_stages().is_empty())
        .then(|| stages_prep::prepare(cx, query, &mut outcome, deadline));
    let widened = variant_spellings::widen(&expanded.query, gene.as_deref());
    let leg = cx.fetch.leg(&ctgov::SPEC, *deadline).fresh(cx.fresh);
    let started = leg.remaining();
    let gene = gene.map(|gene| gene.symbol);
    let conditions = condition
        .as_ref()
        .map_or(query.condition(), std::slice::from_ref);
    let changed = !expanded.inputs.is_empty() || !widened.notices.is_empty();
    let stage_inputs = stages_prep
        .as_ref()
        .map_or(&[][..], |p| p.inputs.as_slice());
    let sent = send(
        &leg,
        &expanded.typed,
        &widened.query,
        (gene.as_deref(), conditions, changed),
        stage_inputs,
    );
    let (result, mut search_notices, searched) = (sent.result, sent.notices, &sent.searched);
    let rejected = request_rejected(result.as_ref().err());
    let generic_rejected = search_notices.is_empty() && rejected && lists_trials(query);
    let version = version_and_sponsor_notice(
        &leg,
        searched,
        gene.as_deref(),
        conditions,
        &result,
        &mut search_notices,
    );
    let error = match_error(&result, version.as_ref().err().copied());
    *deadline = deadline.after_stage(started.saturating_sub(leg.remaining()));
    let mut source = status::source(Source::ClinicalTrialsGov, leg.finish(), error);
    source.notices.extend(search_notices);
    if result.is_ok() {
        source.notices.extend(widened.notices);
        if sent.typed_only {
            retract(&expanded.inputs, &mut source, &mut outcome);
        }
    }
    let stage_failed = stages_prep.is_some_and(|p| p.lookup_failed);
    let missing = earlier
        || stage_failed
        || error.is_some()
        || source.state == SourceState::Stale
        || sent.unread;
    let ctx = (query, searched, sent.next.as_ref(), gene.as_deref());
    status::item(&mut outcome, result.is_ok(), result.is_err(), missing);
    if let Ok(matches) = result {
        match matches {
            Matches::Rows(page) => apply_rows(cx, ctx, page, &mut source, &mut outcome),
            Matches::Sites(found) => apply_sites(found, searched, &mut source, &mut outcome),
            Matches::Drugs(found) => drugs::apply(found, searched, &mut source, &mut outcome),
            Matches::Stages(found) => stages::apply(found, searched, &mut source, &mut outcome),
        }
        source
            .notices
            .extend(ctgov::text_search_notice(searched, gene.as_deref()));
        gene_notice::offer_gene(query, cx.fresh, &mut source, &mut outcome);
        gene_notice::offer_drugs(cx, query, gene.as_deref(), &mut source, &mut outcome);
        gene_notice::offer_unnamed(cx, query, &mut source, &mut outcome);
    }
    finish_search(
        query,
        (rejected, generic_rejected, expanded.failed),
        (version, error),
        source,
        &mut outcome,
    );
    outcome
}

fn apply_sites(
    found: ctgov::SiteCounts,
    searched: &TrialSearch,
    source: &mut biomcp_types::SourceOutcome,
    outcome: &mut Outcome,
) {
    let matched = found.counts.trials_matched;
    condition::empty_exact(searched, Some(matched), source);
    site_count::apply(found, source, outcome);
}

fn match_error(
    result: &Result<Matches, biomcp_fetch::RequestError>,
    unversioned: Option<biomcp_fetch::RequestError>,
) -> Option<biomcp_fetch::RequestError> {
    match result {
        Ok(Matches::Rows(page)) => unversioned.or(page.side_error()),
        Ok(Matches::Sites(found)) => found.unread.or(unversioned),
        Ok(Matches::Drugs(found)) => found.unread.or(unversioned),
        Ok(Matches::Stages(found)) => found.unread.or(unversioned),
        Err(error) => Some(*error),
    }
}

fn apply_rows(
    cx: &Ctx<'_>,
    (query, searched, repeat, gene): (
        &TrialSearch,
        &ResolvedSearch<TrialSearch>,
        Option<&TrialSearch>,
        Option<&str>,
    ),
    page: ctgov::SearchPage,
    source: &mut biomcp_types::SourceOutcome,
    outcome: &mut Outcome,
) {
    if page.condition_word_mismatch {
        condition::word_notice(query, &page, cx.fresh, source, outcome);
    }
    page_notices(searched, gene, &page, source);
    // The registry's token belongs to the request that was sent.
    apply_page(
        query,
        repeat.unwrap_or(query),
        cx.fresh,
        gene,
        outcome,
        page,
    );
}

fn finish_search(
    query: &TrialSearch,
    (rejected, generic_rejected, lookup_failed): (bool, bool, bool),
    (version, error): (
        Result<
            biomcp_adapters::Mapped<Option<biomcp_types::SourceTimestamp>>,
            biomcp_fetch::RequestError,
        >,
        Option<biomcp_fetch::RequestError>,
    ),
    mut source: biomcp_types::SourceOutcome,
    outcome: &mut Outcome,
) {
    if rejected && query.next_page().is_some() {
        continuation::rejected(query, outcome);
    } else if generic_rejected {
        outcome.body = ReplyData::Usage(biomcp_types::UsageError::TextPositionError("query"));
    }
    outcome.local = finish_version(outcome, version, error);
    if lists_trials(query) {
        condition::text_notice(query, &mut source);
    }
    outcome.sources.push(source);
    // A drug-name lookup that did not finish may have left records out (1420).
    crate::drug::search_names::unfinished_lookup(outcome, lookup_failed);
}
enum Matches {
    Rows(ctgov::SearchPage),
    Sites(ctgov::SiteCounts),
    Drugs(ctgov::Drugs),
    Stages(ctgov::DrugStages),
}

/// Whether the reply holds trials, not what is counted or listed across all of them.
fn lists_trials(query: &TrialSearch) -> bool {
    !(query.site_count() || query.drugs() || !query.drug_stages().is_empty())
}

/// What `send` sent and what came back.
struct Sent {
    result: Result<Matches, biomcp_fetch::RequestError>,
    notices: Vec<biomcp_types::SourceNotice>,
    /// The registry refused the widened names, so the typed search was sent.
    typed_only: bool,
    /// The search sent.
    searched: ResolvedSearch<TrialSearch>,
    /// What later pages repeat, when it is not the caller's query.
    next: Option<TrialSearch>,
    /// The spellings trials register could not be read, so the reply is partial.
    unread: bool,
}

/// Send the widened search, or the typed one when the registry refused the widened names, each
/// over every letter case trials register for an exact condition (1416).
fn send(
    leg: &biomcp_fetch::Leg<'_>,
    typed: &ResolvedSearch<TrialSearch>,
    widened: &ResolvedSearch<TrialSearch>,
    (gene, conditions, changed): (Option<&str>, &[biodata::Text], bool),
    stage_inputs: &[ctgov::DrugInput],
) -> Sent {
    let registered = condition::registered_case(leg, widened, (gene, conditions));
    let spell = |q: &ResolvedSearch<TrialSearch>| {
        (registered.spellings.clone()).and_then(|spellings| q.with_exact_spellings(spellings))
    };
    let request = |search: &ResolvedSearch<TrialSearch>| {
        if search.site_count() {
            let (result, notices) = ctgov::site_count(leg, search, gene, conditions);
            (result.map(Matches::Sites), notices)
        } else if search.drugs() {
            let (result, notices) = ctgov::drugs(leg, search, gene, conditions);
            (result.map(Matches::Drugs), notices)
        } else if !search.drug_stages().is_empty() {
            let result = ctgov::drug_stages(leg, search, gene, conditions, stage_inputs);
            (result.map(Matches::Stages), Vec::new())
        } else {
            let (result, notices) = ctgov::search_query(leg, search, gene, conditions);
            (result.map(Matches::Rows), notices)
        }
    };
    let mut respelled = spell(widened);
    let first = respelled.as_ref().unwrap_or(widened);
    let (mut result, mut notices) = request(first);
    let typed_only = changed && crate::drug::search_names::rejected(result.as_ref().err());
    if typed_only {
        respelled = spell(typed);
        let typed = respelled.as_ref().unwrap_or(typed);
        (result, notices) = request(typed);
    }
    if result.is_ok() {
        notices.extend(registered.notice);
    }
    let searched =
        (respelled.clone()).unwrap_or_else(|| if typed_only { typed } else { widened }.clone());
    let next = if changed && !typed_only {
        Some(searched.exact())
    } else {
        respelled.map(|respelled| (*respelled).clone())
    };
    Sent {
        result,
        notices,
        typed_only,
        searched,
        next,
        unread: registered.unread,
    }
}
fn version_and_sponsor_notice(
    leg: &biomcp_fetch::Leg<'_>,
    searched: &biomcp_types::ResolvedSearch<TrialSearch>,
    gene: Option<&str>,
    conditions: &[biodata::Text],
    result: &Result<Matches, biomcp_fetch::RequestError>,
    search_notices: &mut Vec<biomcp_types::SourceNotice>,
) -> Result<
    biomcp_adapters::Mapped<Option<biomcp_types::SourceTimestamp>>,
    biomcp_fetch::RequestError,
> {
    let matches = result.as_ref().map_err(|error| *error)?;
    let version = ctgov::version(leg)?;
    if let Matches::Rows(page) = matches
        && search_notices.is_empty()
    {
        search_notices.extend(ctgov::sponsor_notice(leg, searched, gene, conditions, page));
    }
    Ok(version)
}

fn finish_version(
    outcome: &mut Outcome,
    version: Result<
        biomcp_adapters::Mapped<Option<biomcp_types::SourceTimestamp>>,
        biomcp_fetch::RequestError,
    >,
    error: Option<biomcp_fetch::RequestError>,
) -> Option<biomcp_fetch::RequestError> {
    match version {
        Ok(version) => {
            apply_version(outcome, version);
            error.and_then(status::local)
        }
        Err(version_error) => {
            status::local(version_error).or_else(|| error.and_then(status::local))
        }
    }
}
fn apply_version(
    outcome: &mut Outcome,
    version: biomcp_adapters::Mapped<Option<biomcp_types::SourceTimestamp>>,
) {
    outcome.problems.extend(version.problems);
    if let ReplyData::TrialPage {
        body: Some(body), ..
    } = &mut outcome.body
    {
        body.source_updated = version.value.map(Into::into);
    }
}
/// Whether an earlier source did not answer: a name lookup that did not finish leaves skipped
/// sources, which cost the reply nothing.
fn earlier(outcome: &Outcome) -> bool {
    outcome
        .sources
        .iter()
        .any(|source| source.state != SourceState::Ok)
}
/// Say the registry searched only the typed terms after refusing the widened request.
fn retract(
    inputs: &[biodata::Text],
    source: &mut biomcp_types::SourceOutcome,
    outcome: &mut Outcome,
) {
    if !inputs.is_empty() {
        retract_names(inputs, source, outcome);
    }
    variant_spellings::retract(source);
}
/// Say the registry searched only the typed terms after refusing the expanded names.
fn retract_names(
    inputs: &[biodata::Text],
    source: &mut biomcp_types::SourceOutcome,
    outcome: &mut Outcome,
) {
    crate::drug::search_names::retract(outcome);
    source.notices.extend(
        inputs
            .iter()
            .map(|input| crate::drug::search_names::typed_only(input, Source::ClinicalTrialsGov)),
    );
}
fn page_notices(
    query: &TrialSearch,
    gene: Option<&str>,
    page: &ctgov::SearchPage,
    source: &mut biomcp_types::SourceOutcome,
) {
    if let Some(gene) = gene {
        gene_notice::append(gene, &page.gene_contexts, page.items.len(), source);
    }
    intervention_notices(query, &page.items, source);
    source.count = page.total;
    source.retrieved_count = Some(page.items.len() as u32);
    variant_spellings::codon_notice(query, &page.codon_only, page.codon_error.is_some(), source);
    condition::empty_exact(query, page.total, source);
    empty_acronym_notice(query, page, source);
}
fn empty_acronym_notice(
    query: &TrialSearch,
    page: &ctgov::SearchPage,
    source: &mut biomcp_types::SourceOutcome,
) {
    if query.acronym().is_some()
        && query.next_page().is_none()
        && (page.total == Some(0) || (page.total.is_none() && page.items.is_empty()))
    {
        source.guide(
            "--acronym searches only ClinicalTrials.gov's registry acronym field. Many trial \
             acronyms appear only in the study title; try general text search with --query \
             (or positional text) instead.",
        );
    }
}
fn request_rejected(error: Option<&biomcp_fetch::RequestError>) -> bool {
    matches!(error, Some(biomcp_fetch::RequestError::Source(error)) if error.status == Some(400))
}

fn intervention_notices(
    query: &TrialSearch,
    rows: &[biomcp_types::TrialHeader],
    source: &mut biomcp_types::SourceOutcome,
) {
    if query.count_only() {
        return;
    }
    for row in rows {
        let omitted = row.interventions.total - row.interventions.items.len() as u64;
        if omitted > 0 {
            source
                .notices
                .push(biomcp_types::SourceNotice::RequestGuidance {
                data_date: None,
                message: format!(
                    "Trial {}: interventions omitted: {omitted}; read all registered interventions \
                     with biomcp get trial {} arms.",
                    row.nct_id, row.nct_id,
                )
                .into(),
                retry_after_seconds: None,
            });
        }
    }
}

fn apply_page(
    query: &TrialSearch,
    sent: &TrialSearch,
    fresh: bool,
    symbol: Option<&str>,
    outcome: &mut Outcome,
    mut page: ctgov::SearchPage,
) {
    let refused = page.refusals == biomcp_adapters::Refusal::Refused;
    // A refusal from an earlier stage must survive a clean page.
    outcome.dropped |= refused;
    if refused {
        crate::status::item(outcome, true, false, false);
    }
    if !query.count_only() {
        status::native_page(
            outcome,
            Source::ClinicalTrialsGov,
            query.offset(),
            query.limit(),
            page.total,
            page.received,
        );
    }
    outcome.problems.append(&mut page.problems);
    let short = page.items.len() < query.limit() as usize
        && page
            .total
            .is_some_and(|total| total < u64::from(query.limit()));
    if query.count_only() {
        page.items.clear();
    }
    if short && outcome.status() == Status::Complete {
        outcome.next.extend(
            query
                .wider_searches(symbol.and_then(|value| biodata::Text::new(value).ok()))
                .into_iter()
                .map(|query| {
                    crate::next::Step::run(
                        StepKind::Disambiguate,
                        &[query.source().source()],
                        Request::SearchTrial(query),
                        fresh,
                    )
                }),
        );
    }
    outcome.page = page.total.map(|total| biomcp_types::PageInfo {
        offset: query.offset(),
        returned: page.items.len() as u32,
        total,
        pool: None,
        truncated: None,
    });
    // The registry sends a token on a full last page; only a known total can show that.
    let read = query.offset().saturating_add(page.received);
    let more = page.total.is_none_or(|total| u64::from(read) < total);
    if let Some(token) = page.next.filter(|_| more && !query.count_only()) {
        outcome.next.push(crate::next::Step::run(
            StepKind::Page,
            &[query.source().source()],
            Request::SearchTrial(sent.at_page(token, read)),
            fresh,
        ));
    }
    if let ReplyData::TrialPage {
        body: Some(body), ..
    } = &mut outcome.body
    {
        body.items = (!query.count_only()).then(|| page.items.into());
    }
}
fn empty(query: &TrialSearch) -> Outcome {
    crate::status::finish(
        [crate::status::item_status(false, true, false)],
        crate::status::Parts {
            dropped: false,
            body: (TrialPage {
                drugs: None,
                drug_stages: None,
                items: (!query.count_only() && lists_trials(query)).then(Box::default),
                source_updated: None,
                attribution:
                    "ClinicalTrials.gov; source-native discovery, no eligibility assessment".into(),
                gene_resolution: None,
                condition_resolution: None,
                site_counts: None,
            })
            .with_query(query.clone()),
            page: None,
            sources: Vec::new(),
            problems: Vec::new(),
            next: Vec::new(),
            local: None,
        },
    )
}

struct TrialGene {
    symbol: String,
    change: Option<String>,
}

fn gene<'a>(
    cx: &Ctx<'a>,
    query: &TrialSearch,
    outcome: &mut Outcome,
    deadline: &mut biomcp_fetch::Deadline<'a>,
) -> Option<Option<Box<TrialGene>>> {
    let Some(input) = query.gene() else {
        return Some(None);
    };
    match crate::gene::get::search_identity(cx, input, deadline, outcome) {
        Ok(Some(GeneResolution::Resolved { gene, .. })) => Some(Some(Box::new(TrialGene {
            symbol: gene.symbol.to_string(),
            change: variant_spellings::repeated(cx, query, &gene, outcome, deadline),
        }))),
        Ok(Some(resolution)) => {
            crate::status::item(outcome, true, false, true);
            if let ReplyData::TrialPage {
                body: Some(body), ..
            } = &mut outcome.body
            {
                body.gene_resolution = Some(resolution);
            }
            None
        }
        Ok(None) => None,
        Err(error) => {
            outcome.local = status::local(error);
            None
        }
    }
}
