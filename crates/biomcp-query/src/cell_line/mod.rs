//! Literal source discovery and exact cell identity; no name-based joins.
use biomcp_types::Paged;
use biomcp_types::ReplyBody;
mod all;
mod chembl;
mod get;
pub(crate) use chembl::assay_count;
mod provenance;
mod sections;
use crate::{Ctx, Outcome, status};
use biomcp_adapters::cellosaurus;
use biomcp_types::{
    CellLineFilteredPage, CellLineGet, CellLinePage, CellLineSearchCommand, Reason, ReplyData,
    Request, Source, Status, StepKind,
};
/// Names retain HGNC's ambiguity, failure and literal fallback rules. A resolved gene
/// needs no retry under an earlier symbol because its HGNC ID stays the same.
pub(crate) fn search_gene(cx: &Ctx<'_>, query: &CellLineSearchCommand) -> Outcome {
    if let Some(input) = query.gene().and_then(|gene| gene_number(gene.as_str())) {
        return search_gene_number(cx, query, &input);
    }
    let Some(typed) = query
        .gene()
        .and_then(|gene| gene.as_str().parse::<biodata::GeneSymbol>().ok())
    else {
        let mut out = run_search(cx, query, None);
        if let Some(text) = query.gene()
            && !cx.fetch.disabled(Source::Hgnc)
            && out.page.as_ref().is_some_and(|page| page.total == 0)
        {
            check_literal(cx, text, &mut out);
        }
        return out;
    };
    let command = cx.fetch.command_deadline(cx.budget);
    let mut deadline = command.deadline();
    let mut problems = Vec::new();
    let named = crate::gene::gene_name(cx, &typed, &mut deadline, &mut problems);
    let resolved = match &named.name {
        crate::gene::GeneName::One(gene) => Some(cellosaurus::GeneFilter {
            hgnc: gene.hgnc_id,
            label: Some(&gene.symbol),
        }),
        _ => None,
    };
    command.finish(deadline.remaining());
    let mut out = run_search(cx, &query.with_gene(named.symbol(&typed)), resolved);
    status::append(&mut out.problems, problems);
    let offer = |gene: &biodata::GeneSymbol| {
        crate::next::Step::run(
            StepKind::Disambiguate,
            &[Source::Cellosaurus],
            Request::SearchCellLine(query.restart().with_gene(gene)),
            cx.fresh,
        )
    };
    if let crate::gene::GeneName::Several(genes) = &named.name {
        out.next.splice(0..0, genes.iter().map(offer));
        if matches!(out.status(), Status::Failed | Status::Absent) {
            status::item(&mut out, true, false, true);
        }
    }
    if matches!(named.name, crate::gene::GeneName::Unknown)
        && out.page.as_ref().is_some_and(|page| page.total == 0)
    {
        missing_gene(&mut out, Some(Reason::NotFound));
    }
    let at = biodata::text!("/query/gene");
    named.settle(&mut out, at, crate::gene::found, |gene, _| offer(gene));
    out
}

fn missing_gene(out: &mut Outcome, reason: Option<Reason>) {
    status::missing(out, biodata::text!("/query/gene"), Source::Hgnc, reason);
    if out.status() == Status::Complete {
        status::item(out, true, false, true);
    }
}

/// Keep literal Cellosaurus identifiers that work. On a miss outside the symbol
/// grammar, ask HGNC about the exact text before reporting an unknown name.
fn check_literal(cx: &Ctx<'_>, text: &biodata::Text, out: &mut Outcome) {
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    let leg = cx
        .fetch
        .leg(&biomcp_adapters::hgnc::SPEC, deadline)
        .fresh(cx.fresh);
    let result = crate::gene::resolve(&leg, &biomcp_types::GeneInput::Text(text.clone()));
    let error = result.as_ref().err().copied();
    let mut source = status::source(Source::Hgnc, leg.finish(), error);
    command.finish(deadline.remaining());
    let reason = match result {
        Ok(read) => {
            status::append(&mut out.problems, read.problems);
            if read.refusals == biomcp_adapters::Refusal::None
                && matches!(read.value, biomcp_types::GeneResolution::NotFound {})
                && source.state == biomcp_types::SourceState::Ok
            {
                source.guide(format!(
                    "HGNC names no current gene {text}. Cellosaurus searched the variation text as typed."
                ));
                Some(Reason::NotFound)
            } else {
                source.guide("Cellosaurus searched the variation text as typed. Try an approved gene symbol or HGNC ID.");
                None
            }
        }
        Err(error) => {
            out.local = out.local.or(status::local(error));
            status::reason(error)
        }
    };
    out.sources.insert(0, source);
    missing_gene(out, reason);
}

/// Allow space after a namespace separator, leaving all identifier rules to GeneInput.
fn gene_number(value: &str) -> Option<biomcp_types::GeneInput> {
    if let Some((prefix, id)) = value.split_once(':') {
        return biomcp_types::GeneInput::parse_number(&format!("{prefix}:{}", id.trim_start()));
    }
    biomcp_types::GeneInput::parse_number(value)
}

fn search_gene_number(
    cx: &Ctx<'_>,
    query: &CellLineSearchCommand,
    input: &biomcp_types::GeneInput,
) -> Outcome {
    if cx.fetch.disabled(Source::Cellosaurus) {
        return run_search(cx, query, None);
    }
    let command = cx.fetch.command_deadline(cx.budget);
    let mut deadline = command.deadline();
    let mut out = empty(search_body(
        CellLinePage {
            items: Box::default(),
            variation_match: None,
            release: None,
            fetched: None,
        },
        query,
    ));
    let resolved = match crate::gene::number::lookup_identity(
        cx,
        input,
        &[Source::Cellosaurus],
        &mut deadline,
        &mut out,
    ) {
        Ok(Some(resolved)) => resolved,
        Ok(None) => {
            command.finish(deadline.remaining());
            return out;
        }
        Err(error) => {
            out.local = status::local(error);
            status::item(&mut out, false, true, false);
            command.finish(deadline.remaining());
            return out;
        }
    };
    let reply = match resolved {
        biomcp_types::GeneResolution::Resolved { gene, .. } => {
            finish_gene_number(cx, query, input, &gene, deadline, out)
        }
        biomcp_types::GeneResolution::Ambiguous { candidates } => {
            for candidate in candidates.iter().take(5) {
                let checked = query.restart().with_gene(&candidate.gene.symbol);
                out.next.push(crate::next::Step::run(
                    StepKind::Disambiguate,
                    &[Source::Cellosaurus],
                    Request::SearchCellLine(checked),
                    cx.fresh,
                ));
            }
            crate::gene::number::skip_ambiguous(&mut out, &[Source::Cellosaurus], input);
            status::missing(&mut out, biodata::text!("/query/gene"), Source::Hgnc, None);
            out
        }
        other => {
            crate::gene::number::skip_absent(&mut out, &[Source::Cellosaurus], input, &other);
            status::item(&mut out, false, false, false);
            out
        }
    };
    command.finish(deadline.remaining());
    reply
}

fn finish_gene_number(
    cx: &Ctx<'_>,
    query: &CellLineSearchCommand,
    input: &biomcp_types::GeneInput,
    gene: &biodata::Gene,
    deadline: biomcp_fetch::Deadline<'_>,
    hgnc: Outcome,
) -> Outcome {
    let resolved = cellosaurus::GeneFilter {
        hgnc: gene.hgnc_id,
        label: None,
    };
    let mut reply = search(cx, query, Some(resolved), deadline);
    if let Some(source) = reply
        .sources
        .iter_mut()
        .find(|s| s.source == Source::Cellosaurus)
        && matches!(
            source.state,
            biomcp_types::SourceState::Ok | biomcp_types::SourceState::Stale
        )
    {
        source.notices.insert(
            0,
            biomcp_types::SourceNotice::RequestGuidance {
                data_date: None,
                message: format!(
                    "BioMCP searched Cellosaurus for {} ({}), the human gene identified by {input}.",
                    gene.hgnc_id, gene.symbol
                ).into(),
                retry_after_seconds: None,
            },
        );
    }
    let hgnc_stale = hgnc
        .sources
        .iter()
        .any(|s| s.state == biomcp_types::SourceState::Stale);
    reply.sources.splice(0..0, hgnc.sources);
    status::append(&mut reply.problems, hgnc.problems);
    if hgnc_stale {
        if reply.status() == Status::Complete {
            status::item(&mut reply, true, false, true);
            status::missing(
                &mut reply,
                biodata::text!("/query/gene"),
                Source::Hgnc,
                None,
            );
        }
        if !reply.next.iter().any(|step| step.0 == StepKind::Fresh) {
            reply.next.push(crate::next::Step::run(
                StepKind::Fresh,
                &[Source::Hgnc, Source::Cellosaurus],
                Request::SearchCellLine(query.clone()),
                true,
            ));
        }
    }
    reply
}

/// One native window; a full or past-the-end one also reads Cellosaurus's own count.
fn run_search(
    cx: &Ctx<'_>,
    query: &CellLineSearchCommand,
    resolved: Option<cellosaurus::GeneFilter<'_>>,
) -> Outcome {
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    let mut out = search(cx, query, resolved, deadline);
    if query.gene().is_some() && cx.fetch.disabled(Source::Hgnc) {
        missing_gene(&mut out, Some(Reason::Disabled));
    }
    command.finish(deadline.remaining());
    out
}

fn search(
    cx: &Ctx<'_>,
    query: &CellLineSearchCommand,
    resolved: Option<cellosaurus::GeneFilter<'_>>,
    deadline: biomcp_fetch::Deadline<'_>,
) -> Outcome {
    let leg = cx.fetch.leg(&cellosaurus::SPEC, deadline).fresh(cx.fresh);
    let reply = cellosaurus::search(&leg, query, resolved);
    let error = reply.as_ref().err().copied();
    // Only a full window can leave rows unread; a short one ends the source's matches.
    // An empty page past the start says nothing of how many came before, so it also asks.
    let full = reply
        .as_ref()
        .is_ok_and(|page| page.received == query.limit());
    let past_end = query.offset() > 0 && reply.as_ref().is_ok_and(|page| page.received == 0);
    let count = match &reply {
        Ok(page) if full || past_end => Some(cellosaurus::count(&leg, page)),
        _ => None,
    };
    let mut out = empty(search_body(
        CellLinePage {
            items: Box::default(),
            variation_match: None,
            release: None,
            fetched: None,
        },
        query,
    ));
    let mut source = status::source(Source::Cellosaurus, leg.finish(), error);
    if query.gene().is_some() && cx.fetch.disabled(Source::Hgnc) && reply.is_ok() {
        source.guide("HGNC is disabled. Cellosaurus searched the variation text as typed.");
    }
    source.notices.extend(disease_scope(query));
    out.sources.push(source);
    out.local = error.and_then(status::local);
    if let Ok(page) = reply {
        out.include_refusals(page.refusals);
        out.problems.extend(page.problems);
        for row in &page.items {
            out.next.push(crate::next::Step::new(
                StepKind::Disambiguate,
                &[biomcp_types::Source::Cellosaurus],
                run(Request::GetCellLine(CellLineGet::accession(
                    row.identity.accession.clone(),
                ))),
            ));
        }
        let read = u64::from(query.offset()) + u64::from(page.received);
        let total = report_total(&mut out, query, read, page.items.len(), count);
        if full
            && total.is_none_or(|total| read < total)
            && let Some(offset) = query.offset().checked_add(query.limit())
        {
            out.next.push(crate::next::Step::new(
                StepKind::Page,
                &[biomcp_types::Source::Cellosaurus],
                run(Request::SearchCellLine(query.at_offset(offset))),
            ));
        }
        status::search(&mut out);
        mutation_caution(cx, &mut out, query);
        out.body = search_body(
            CellLinePage {
                items: page.items.into(),
                variation_match: match resolved {
                    Some(gene) => query.gene_variation_match(gene.hgnc, gene.label),
                    None => query.variation_match(),
                },
                release: None,
                fetched: page
                    .metadata
                    .fetched
                    .and_then(|value| u64::try_from(value).ok()),
            },
            query,
        );
        provenance::attach(cx, deadline, &mut out);
    }
    recovery(&mut out, Request::SearchCellLine(query.clone()));
    out
}
/// Say what a count of lines leaves open where the source may write the change another way.
fn mutation_caution(cx: &Ctx<'_>, out: &mut Outcome, query: &CellLineSearchCommand) {
    let found = out.page.as_ref().is_none_or(|page| page.total > 0);
    let Some((message, partial)) = query.mutation_caution(found) else {
        return;
    };
    for source in &mut out.sources {
        source.guide(message.clone());
    }
    if !found && let Some(stop) = query.stop_spelling() {
        out.next.push(crate::next::Step::run(
            StepKind::Configure,
            &[Source::Cellosaurus],
            Request::SearchCellLine(stop),
            cx.fresh,
        ));
    }
    let Some(at) = partial else {
        return;
    };
    status::missing(out, at, Source::Cellosaurus, None);
    if out.status() == Status::Complete {
        status::item(out, true, false, true);
    }
}
/// Cellosaurus matches `din` as a phrase in NCIt disease names or one NCIt ID, with no narrower diseases.
/// Checked live 2026-11-16: "Melanoma" also returns Uveal melanoma lines, but "Pancreatic
/// adenocarcinoma" returns no Pancreatic ductal adenocarcinoma lines, and C3224 (melanoma) returns Melanoma lines only.
fn disease_scope(query: &CellLineSearchCommand) -> Option<biomcp_types::SourceNotice> {
    query
        .disease()
        .map(|_| biomcp_types::SourceNotice::RequestGuidance {
            data_date: None,
            message: "Cellosaurus matched --disease to each line's NCIt disease: an ID \
                matches that disease only, and a name matches those words in that order \
                anywhere in the disease name. Narrower NCIt diseases are not added, so a \
                subtype whose name breaks the phrase, such as Pancreatic ductal \
                adenocarcinoma for Pancreatic adenocarcinoma, is a separate search."
                .into(),
            retry_after_seconds: None,
        })
}
/// Cellosaurus's own count on a full or empty later page, else the rows read to the end.
/// A failed count leaves no total and says so; the page step still follows a full page.
fn report_total(
    out: &mut Outcome,
    query: &CellLineSearchCommand,
    read: u64,
    returned: usize,
    count: Option<Result<u64, biomcp_fetch::RequestError>>,
) -> Option<u64> {
    let source = out
        .sources
        .iter_mut()
        .find(|s| s.source == Source::Cellosaurus);
    let total = match (count, source) {
        (None, _) => Some(read),
        (Some(Ok(found)), source) => {
            if let Some(source) = source {
                source.count = Some(found);
            }
            Some(found)
        }
        (Some(Err(_)), source) => {
            if let Some(source) = source {
                source
                    .notices
                    .push(biomcp_types::SourceNotice::RequestGuidance {
                        data_date: None,
                        message: "BioMCP could not read Cellosaurus's match count, so this \
                            page has no total; a full page still has a next page step."
                            .into(),
                        retry_after_seconds: None,
                    });
            }
            None
        }
    };
    if let Some(total) = total {
        out.page = Some(biomcp_types::PageInfo {
            offset: query.offset(),
            returned: u32::try_from(returned).unwrap_or(u32::MAX),
            total,
            pool: None,
            truncated: None,
        });
    }
    total
}
/// Retrieve one verified identity, with unselected candidates on ambiguity.
pub(crate) fn get(cx: &Ctx<'_>, query: &CellLineGet) -> Outcome {
    get::get(cx, query)
}
use crate::next::run;
pub(super) use crate::status::empty;
fn recovery(out: &mut Outcome, request: Request) {
    if out.sources.iter().any(|s| {
        matches!(
            s.state,
            biomcp_types::SourceState::Failed | biomcp_types::SourceState::Stale
        )
    }) {
        out.next.push(crate::next::Step::run(
            StepKind::Fresh,
            &[biomcp_types::Source::Cellosaurus],
            request,
            true,
        ));
    }
}

fn search_body(page: CellLinePage, query: &CellLineSearchCommand) -> ReplyData {
    if let Some(literal) = query.unfiltered() {
        page.with_query(literal)
    } else {
        CellLineFilteredPage(page).with_query(query.clone())
    }
}
