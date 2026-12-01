//! Direct sequence identity never inherits another isoform's residues or audit.
use crate::{Ctx, Outcome, status};
use biodata::{ProteinSequence, Text};
use biomcp_adapters::{Mapped, uniprot};
use biomcp_fetch::{Absent, Leg, RequestError, SourceError};
use biomcp_types::ReplyBody;
use biomcp_types::{
    Problem, ProblemCode, ProteinSequenceQuery, ProteinSequenceResult, Reason, Request, Source,
    StepKind,
};
fn read(
    leg: &Leg<'_>,
    q: &ProteinSequenceQuery,
    out: &mut Outcome,
) -> Result<Mapped<Option<ProteinSequence>>, RequestError> {
    if q.isoform.as_str().contains('-') {
        return uniprot::sequence(leg, &q.isoform).absent().map(no_problems);
    }
    let mapped = match uniprot::lookup_exact(leg, &q.isoform)? {
        uniprot::Lookup::Card(mapped) => mapped,
        uniprot::Lookup::Outside(scope) => {
            super::refuse(out, "isoform", super::scope_message(scope).0);
            return Ok(no_problems(None));
        }
    };
    let value = mapped
        .value
        .map(|entry| {
            entry
                .sequence
                .filter(|sequence| sequence.accession == q.isoform)
                .ok_or(RequestError::Source(SourceError {
                    source: Source::UniProt,
                    reason: Reason::BadReply,
                    status: None,
                    tls_cause: None,
                    retry_after: None,
                }))
        })
        .transpose()?;
    Ok(Mapped {
        refusals: mapped.refusals,
        value,
        problems: mapped.problems,
    })
}
fn no_problems(value: Option<ProteinSequence>) -> Mapped<Option<ProteinSequence>> {
    Mapped {
        refusals: biomcp_adapters::Refusal::None,
        value,
        problems: Vec::new(),
    }
}

pub(super) fn problem(id: &biodata::UniProtIsoform) -> Problem {
    Problem {
        source: Source::UniProt,
        record: Text::new(id.as_str()).ok(),
        field: "sequence.identity_or_residues".into(),
        code: ProblemCode::ValueUnknown,
    }
}
pub(super) fn run(cx: &Ctx<'_>, q: &ProteinSequenceQuery) -> Outcome {
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    let leg = cx.fetch.leg(&uniprot::SPEC, deadline).fresh(cx.fresh);
    let mut out = super::empty(biomcp_types::ProteinSequenceResult::into_reply(
        q.clone(),
        None,
    ));
    let error = match read(&leg, q, &mut out) {
        Ok(mapped) => {
            if !matches!(out.body, biomcp_types::ReplyData::Usage(_)) {
                out.include_refusals(mapped.refusals);
                out.problems = mapped.problems;
                status::item(&mut out, mapped.value.is_some(), false, false);
                out.body = ProteinSequenceResult::into_reply(
                    q.clone(),
                    mapped
                        .value
                        .map(|sequence| ProteinSequenceResult { sequence }),
                );
            }
            None
        }
        Err(error) => {
            if status::reason(error) == Some(Reason::BadReply) {
                out.problems.push(problem(&q.isoform));
            }
            Some(error)
        }
    };
    let mut source = status::source(Source::UniProt, leg.finish(), error);
    let scoped = error.and_then(status::reason) == Some(Reason::OutOfScope);
    if scoped {
        source.set_status(biomcp_types::SourceStatus::Skipped(Some(
            Reason::OutOfScope,
        )));
        source.guide("BioMCP covers sequences for reviewed human proteins only.");
        status::item(&mut out, false, false, false);
    }
    out.sources.push(source);
    if error.is_some() && !scoped {
        out.next.push(crate::next::Step::run(
            StepKind::Fresh,
            &[biomcp_types::Source::UniProt],
            Request::ProteinSequence(q.clone()),
            true,
        ));
    } else if out
        .sources
        .iter()
        .any(|s| s.state == biomcp_types::SourceState::Stale)
    {
        crate::status::item(&mut out, true, false, true);
    }
    out.local = error.and_then(status::local);
    command.finish(deadline.remaining());
    out
}
