//! One lookup, sentence and skip rule for word-sending searches given a gene number (1726, 1727).
use crate::{Ctx, Outcome};
use biomcp_adapters::registry;
use biomcp_fetch::{Deadline, RequestError};
use biomcp_types::{GeneInput, GeneResolution, Reason, Source, SourceNotice, SourceStatus};

/// Notice naming the HGNC approved symbol searched in place of a gene number.
pub(crate) fn searched_notice(source: Source, input: &GeneInput, symbol: &str) -> SourceNotice {
    let name = registry::display_name(source);
    SourceNotice::RequestGuidance {
        data_date: None,
        message: format!(
            "BioMCP searched {name} for {symbol}, the HGNC approved symbol for {input}."
        )
        .into(),
        retry_after_seconds: None,
    }
}

/// Skip each word source with its own display name in `message`.
pub(crate) fn skip_sources(
    out: &mut Outcome,
    sources: &[Source],
    reason: Reason,
    message: impl Fn(&str) -> String,
) {
    for &source in sources {
        let mut outcome = registry::outcome(source, SourceStatus::Skipped(Some(reason)));
        outcome.guide(message(registry::display_name(source)));
        out.sources.push(outcome);
    }
}

/// Resolve a gene input through HGNC, skipping each waiting word source when HGNC cannot answer.
pub(crate) fn lookup_identity<'a>(
    cx: &Ctx<'a>,
    input: &GeneInput,
    word_sources: &[Source],
    deadline: &mut Deadline<'a>,
    out: &mut Outcome,
) -> Result<Option<GeneResolution>, RequestError> {
    match super::get::search_identity(cx, input, deadline, out) {
        Ok(Some(resolved)) => Ok(Some(resolved)),
        Ok(None) => {
            skip_sources(out, word_sources, Reason::NoJoinId, |name| {
                format!("HGNC could not look up {input}, so {name} was not searched.")
            });
            Ok(None)
        }
        Err(error) => {
            let disabled = crate::status::reason(error) == Some(Reason::Disabled);
            skip_sources(out, word_sources, Reason::NoJoinId, |name| {
                if disabled {
                    format!(
                        "HGNC is disabled, so {input} could not be looked up and {name} was not searched."
                    )
                } else {
                    format!("HGNC could not look up {input}, so {name} was not searched.")
                }
            });
            Err(error)
        }
    }
}

/// Skip each word source when HGNC has no current gene (not found or withdrawn).
pub(crate) fn skip_absent(
    out: &mut Outcome,
    word_sources: &[Source],
    input: &GeneInput,
    resolved: &GeneResolution,
) {
    let reason = if matches!(resolved, GeneResolution::NotFound {}) {
        Reason::NotFound
    } else {
        Reason::NoJoinId
    };
    skip_sources(out, word_sources, reason, |name| {
        format!("HGNC has no current gene for {input}, so {name} was not searched.")
    });
}

/// Skip each word source when HGNC matched more than one current gene.
pub(crate) fn skip_ambiguous(out: &mut Outcome, word_sources: &[Source], input: &GeneInput) {
    if word_sources.is_empty() {
        return;
    }
    skip_sources(out, word_sources, Reason::NoJoinId, |name| {
        format!("HGNC matched more than one gene for {input}, so {name} was not searched.")
    });
    crate::status::item(out, true, false, true);
}
