//! Share the protocol fields that NCI supplies.
use crate::{
    mapped::Problems,
    registry::records::{RecordKind, record_url},
};
use biodata::{Identifier, Markdown, TrialCard, TrialLifecycleStatus, TrialPhase};
use biomcp_types::{NciArmRecord, NciDisease, NciStatusFilter, NciTrialPhase, Source};

pub(super) fn protocol(
    row: &mut super::trial_raw::Trial,
    p: &mut Problems,
    diseases: &[NciDisease],
    arms: &[NciArmRecord],
) -> (TrialCard, Option<NciTrialPhase>, Option<Box<str>>) {
    let title = p.source_field("brief_title", row.brief_title.take());
    let status = p.field("current_trial_status", row.current_trial_status.take());
    let phase = p.field("phase", row.phase.take());
    let summary = p.field("brief_summary", row.brief_summary.take());
    let card = TrialCard {
        id: Identifier::new(biodata::text!("nci"), row.nci_id.clone()),
        secondary_ids: Box::new([row.nct_id.into()]),
        title: title.map(|text| text.as_str().into()),
        status: status.as_ref().map(|text| text.as_str().into()),
        lifecycle_status: status.as_ref().and_then(|text| lifecycle(text.as_str())),
        phases: phases(phase.as_ref()).into(),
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
        brief_summary: summary.as_deref().and_then(|text| Markdown::new(text).ok()),
        url: record_url(Source::Nci, RecordKind::Trial, row.nci_id.as_str())
            .unwrap_or_default()
            .into(),
    };
    (card, phase, summary)
}

// NCI publishes the shared lifecycle equivalents for its CTEP labels.
// https://dctd.cancer.gov/research/ctep-trials/trial-development/trial-status-information.pdf
fn lifecycle(native: &str) -> Option<TrialLifecycleStatus> {
    match native.parse::<NciStatusFilter>().ok()? {
        NciStatusFilter::Active => Some(TrialLifecycleStatus::Recruiting),
        NciStatusFilter::ClosedToAccrual
        | NciStatusFilter::ClosedToAccrualAndIntervention
        | NciStatusFilter::Complete => Some(TrialLifecycleStatus::ActiveNotRecruiting),
        NciStatusFilter::TemporarilyClosedToAccrual
        | NciStatusFilter::TemporarilyClosedToAccrualAndIntervention => {
            Some(TrialLifecycleStatus::Suspended)
        }
        NciStatusFilter::AdministrativelyComplete => Some(TrialLifecycleStatus::Terminated),
        NciStatusFilter::EnrollingByInvitation => Some(TrialLifecycleStatus::EnrollingByInvitation),
        NciStatusFilter::Withdrawn => Some(TrialLifecycleStatus::Withdrawn),
        _ => None,
    }
}

fn phases(native: Option<&NciTrialPhase>) -> &'static [TrialPhase] {
    use TrialPhase::{NotApplicable, Phase1, Phase2, Phase3, Phase4};
    match native {
        Some(NciTrialPhase::Phase1) => &[Phase1],
        Some(NciTrialPhase::Phase1And2) => &[Phase1, Phase2],
        Some(NciTrialPhase::Phase2) => &[Phase2],
        Some(NciTrialPhase::Phase2And3) => &[Phase2, Phase3],
        Some(NciTrialPhase::Phase3) => &[Phase3],
        Some(NciTrialPhase::Phase4) => &[Phase4],
        Some(NciTrialPhase::NotApplicable) => &[NotApplicable],
        _ => &[],
    }
}
