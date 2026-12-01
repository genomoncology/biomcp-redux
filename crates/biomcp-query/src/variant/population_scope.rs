//! Recognize variant classes outside the gnomAD short-variant endpoint.
use biodata::hgvs::{Location, NaEdit, Position, PositionAnchor};
use biomcp_adapters::gnomad::variant::{DATASET, RELEASE, scope_help};
use biomcp_types::{Reason, Source, SourceOutcome, SourceState, VariantHeader, VariantInput};

pub(super) fn dataset(sources: &[SourceOutcome]) -> Option<String> {
    sources
        .iter()
        .any(|source| {
            source.source == Source::Gnomad
                && (source.state != SourceState::Skipped
                    || source.reason == Some(Reason::OutOfScope))
        })
        .then(|| format!("{DATASET}/{RELEASE}"))
}

pub(super) fn skipped() -> SourceOutcome {
    super::scope::outcome(Source::Gnomad, &scope_help())
}

pub(super) fn input_outside(input: &VariantInput) -> bool {
    outside(&input.native_hgvs())
}

pub(super) fn candidate_outside(candidates: &[VariantHeader]) -> bool {
    let [candidate] = candidates else {
        return false;
    };
    candidate
        .identity
        .representations
        .iter()
        .any(|form| outside(form.expression.value().as_str()))
}

fn outside(notation: &str) -> bool {
    let Some((_, body)) = notation.split_once(':') else {
        return false;
    };
    if super::scope::mitochondrial(notation) {
        return true;
    }
    // HGVS repeat and copy counts follow the motif or the end of a range.
    let repeat = body.split_once('[').is_some_and(|(prefix, suffix)| {
        prefix
            .as_bytes()
            .last()
            .is_some_and(|b| b.is_ascii_digit() || b"ACGTN)".contains(b))
            && suffix.split_once(']').is_some_and(|(count, _)| {
                count.bytes().all(|b| b"0123456789_()?".contains(&b)) && !count.is_empty()
            })
    });
    if repeat && matches!(body.get(..2), Some("g." | "c." | "n.")) {
        return true;
    }
    match super::scope::nucleotide_edit(notation) {
        Some((NaEdit::Inversion, _)) => true,
        Some((
            NaEdit::Deletion(_) | NaEdit::Duplication(_) | NaEdit::Delins { .. },
            Location::Range(start, end),
        )) => structural_span(start, end),
        _ => false,
    }
}

// gnomAD classifies structural spans starting at 50 bp.
fn structural_span(start: Position, end: Position) -> bool {
    match (start, end) {
        (
            Position {
                anchor: PositionAnchor::Absolute(start),
                offset: None,
            },
            Position {
                anchor: PositionAnchor::Absolute(end),
                offset: None,
            },
        ) => end.get().saturating_sub(start.get()) >= 49,
        _ => false,
    }
}
