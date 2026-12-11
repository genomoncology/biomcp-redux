//! Share the protocol fields that NCI supplies.
use crate::{
    mapped::Problems,
    registry::records::{RecordKind, record_url},
};
use biodata::{Identifier, Markdown, TrialIdentifier, TrialProtocol};
use biomcp_types::{NciArmRecord, Problem, ProblemCode, Source};

pub(super) fn protocol(
    row: &mut super::trial_raw::Trial,
    problems: &mut Problems,
    diseases: &[biodata::TrialDisease],
    arms: &[NciArmRecord],
    summary: Option<&str>,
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
    TrialProtocol {
        id: Identifier::new(biodata::text!("nci"), row.nci_id.clone()),
        secondary_ids: Some(
            row.nct_id
                .into_iter()
                .map(|id| TrialIdentifier::new(id.into(), None))
                .collect(),
        ),
        title: problems
            .source_field("brief_title", row.brief_title.take())
            .map(|text| text.as_str().into()),
        status: problems
            .field("current_trial_status", row.current_trial_status.take())
            .map(|text| text.as_str().into()),
        phases: phase
            .into_iter()
            .map(|phase| phase.as_str().into())
            .collect(),
        study_type: None,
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
        sponsor: None,
        start: None,
        primary_completion: None,
        completion: None,
        updated: None,
        updated_kind: None,
        brief_summary: problems.optional("brief_summary", summary.map(Markdown::new)),
        url: record_url(Source::Nci, RecordKind::Trial, row.nci_id.as_str()).map(Into::into),
    }
}
