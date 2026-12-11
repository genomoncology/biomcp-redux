//! Share the protocol fields that NCI supplies.
use crate::{
    mapped::Problems,
    registry::records::{RecordKind, record_url},
};
use biodata::{Identifier, Markdown, TrialIdentifier, TrialProtocol, TrialProtocolSummary};
use biomcp_types::{NciArmRecord, Problem, ProblemCode, Source};

pub(super) fn protocol(
    row: &mut super::trial_raw::Trial,
    problems: &mut Problems,
    diseases: &[biodata::TrialDisease],
    arms: &[NciArmRecord],
    summary_text: Option<&str>,
) -> TrialProtocol {
    let phase = problems.field("phase", row.phase.take());
    // A phase outside NCI's published list is kept as sent and named as unknown.
    if phase
        .as_ref()
        .is_some_and(|phase| phase.as_str().parse::<biodata::NciTrialPhase>().is_err())
    {
        problems.list.push(Problem {
            source: Source::Nci,
            record: Some(row.nci_id.clone()),
            field: "phase".into(),
            code: ProblemCode::ValueUnknown,
        });
    }
    let id = Identifier::new(biodata::text!("nci"), row.nci_id.clone());
    let summary = TrialProtocolSummary {
        title: problems
            .source_field("brief_title", row.brief_title.take())
            .map(|text| text.as_str().into()),
        acronym: native(problems, "acronym", row.acronym.take()),
        official_title: native(problems, "official_title", row.official_title.take()),
        status: problems
            .field("current_trial_status", row.current_trial_status.take())
            .map(|text| text.as_str().into()),
        why_stopped: native(problems, "why_study_stopped", row.why_study_stopped.take()),
        phases: phase
            .into_iter()
            .map(|phase| phase.as_str().into())
            .collect(),
        primary_purpose: native(problems, "primary_purpose", row.primary_purpose.take()),
        sponsor: None,
        start: None,
        primary_completion: None,
        updated: None,
        has_results: None,
        url: record_url(Source::Nci, RecordKind::Trial, row.nci_id.as_str()).map(Into::into),
    };
    TrialProtocol {
        id,
        summary,
        secondary_ids: Some(
            row.nct_id
                .into_iter()
                .map(|id| TrialIdentifier::new(id.into(), None))
                .collect(),
        ),
        study_type: None,
        enrollment: None,
        conditions: diseases
            .iter()
            .filter_map(|disease| disease.name.as_ref().map(|name| name.as_str().into()))
            .collect(),
        interventions: arms
            .iter()
            .filter_map(|arm| match arm {
                NciArmRecord::Intervention { data, .. } => {
                    data.name.as_ref().map(|name| name.as_str().into())
                }
                NciArmRecord::Arm { .. } => None,
            })
            .collect(),
        completion: None,
        updated_kind: None,
        updated_unlisted_kind: None,
        results_first_posted: None,
        brief_summary: problems.optional("brief_summary", summary_text.map(Markdown::new)),
    }
}

/// A native NCI text field as published. Search rows request only their own fields, so these are
/// filled on `get trial` and left out of search rows.
fn native(
    problems: &mut Problems,
    field: &str,
    value: Option<crate::raw::Field<crate::native_text::NativeText>>,
) -> Option<Box<str>> {
    problems
        .source_field(field, value)
        .map(|text| text.as_str().into())
}
