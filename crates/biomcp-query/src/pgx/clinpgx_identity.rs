//! Resolve ClinPGx gene selectors against HGNC before reading annotations.
use crate::{Ctx, Outcome, gene, status};
use biodata::{GeneSymbol, Text};
use biomcp_adapters::{hgnc, registry};
use biomcp_fetch::{Deadline, InputError, RequestError};
use biomcp_types::{
    GeneGet, GeneInput, GeneResolution, Reason, Request, Source, SourceState, SourceStatus,
    StepKind,
};

pub(super) fn resolve(
    cx: &Ctx<'_>,
    symbol: &GeneSymbol,
    deadline: Deadline<'_>,
    out: &mut Outcome,
) -> Result<Option<GeneSymbol>, RequestError> {
    let input = GeneInput::Text(Text::new(symbol.as_str()).map_err(|_| InputError::Serialization)?);
    let leg = cx.fetch.leg(&hgnc::SPEC, deadline).fresh(cx.fresh);
    let resolved = gene::resolve(&leg, &input);
    let source = status::source(Source::Hgnc, leg.finish(), resolved.as_ref().err().copied());
    let stale = source.state == SourceState::Stale;
    out.sources.push(source);
    let mapped = resolved?;
    out.include_refusals(mapped.refusals);
    status::append(&mut out.problems, mapped.problems);
    if let GeneResolution::Resolved { gene, .. } = mapped.value {
        return Ok(Some(gene.symbol.clone()));
    }
    out.sources.push(registry::outcome(
        Source::ClinPgx,
        SourceStatus::Skipped(Some(Reason::NoJoinId)),
    ));
    if matches!(mapped.value, GeneResolution::Ambiguous { .. }) {
        let query = GeneGet::new(vec![input].into()).map_err(|_| InputError::Serialization)?;
        out.next.push(crate::next::Step::run(
            StepKind::Disambiguate,
            &[Source::Hgnc],
            Request::GetGene(query),
            cx.fresh,
        ));
    } else {
        status::item(out, false, stale || out.dropped, false);
    }
    Ok(None)
}

/// Classify a clean empty collection as absent, including an upstream no-match reply.
pub(super) fn collection_status(out: &mut Outcome, total: u64) {
    let incomplete = out.dropped || out.sources.iter().any(|s| s.state == SourceState::Stale);
    status::item(out, total > 0 || incomplete, false, incomplete);
}
