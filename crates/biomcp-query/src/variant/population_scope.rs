//! Recognize variant classes outside the gnomAD short-variant endpoint.
use biodata::hgvs::{
    self, Change, Hgvs, Location, NaBody, NaCode, NaEdit, Position, PositionAnchor,
};
use biodata::{Code, Outcome};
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
    match hgvs::parse(body).outcome {
        Outcome::Parsed(Hgvs {
            change: Change::Nucleotide(change),
            ..
        }) => match change.body {
            NaBody::Edit {
                edit: NaEdit::Inversion,
                ..
            } => true,
            NaBody::Edit {
                edit: NaEdit::Deletion(_) | NaEdit::Duplication(_) | NaEdit::Delins { .. },
                location: Location::Range(start, end),
            } => super::scope::mitochondrial(notation) || structural_span(start, end),
            NaBody::Edit { edit, .. } if !matches!(edit, NaEdit::Unknown | NaEdit::Same) => {
                super::scope::mitochondrial(notation)
            }
            _ => false,
        },
        Outcome::Unsupported(refusal)
            if refusal.code == Code::Nucleotide(NaCode::RepeatUnsupported) =>
        {
            repeat_count(body)
        }
        _ => false,
    }
}

// The parser identifies the repeat but leaves its count and trailing text unread.
fn repeat_count(body: &str) -> bool {
    matches!(body.get(..2), Some("g." | "c." | "n." | "m."))
        && body
            .split_once('[')
            .and_then(|(_, raw)| raw.strip_suffix(']'))
            .is_some_and(checked_count)
}

fn checked_count(count: &str) -> bool {
    let number = |text: &str| {
        text.bytes()
            .all(|byte| byte.is_ascii_digit())
            .then(|| text.parse::<u32>().ok())
            .flatten()
            .filter(|count| *count > 0)
    };
    if let Some((start, end)) = count
        .strip_prefix('(')
        .and_then(|range| range.strip_suffix(')'))
        .and_then(|range| range.split_once('_'))
    {
        return number(start)
            .zip(number(end))
            .is_some_and(|(start, end)| start <= end);
    }
    count == "?" || number(count).is_some()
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
