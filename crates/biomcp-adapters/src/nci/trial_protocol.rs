//! Share the protocol fields that NCI supplies.
use crate::{
    mapped::Problems,
    registry::records::{RecordKind, record_url},
};
use biodata::{Identifier, Markdown, Text, TrialCard, TrialLifecycleStatus, TrialPhase};
use biomcp_types::{NciArmRecord, NciDisease, NciStatusFilter, NciTrialPhase, Source};

#[derive(Debug)]
pub(super) struct NativeCard {
    pub(super) title: Option<Text>,
    pub(super) status: Option<Text>,
    pub(super) phase: Option<NciTrialPhase>,
    pub(super) summary: Option<Box<str>>,
}
impl NativeCard {
    pub(super) fn read(row: &mut super::trial_raw::Trial, problems: &mut Problems) -> Self {
        Self {
            title: problems.source_field("brief_title", row.brief_title.take()),
            status: problems.field("current_trial_status", row.current_trial_status.take()),
            phase: problems.field("phase", row.phase.take()),
            summary: problems.field("brief_summary", row.brief_summary.take()),
        }
    }
}

pub(super) fn protocol(
    row: &super::trial_raw::Trial,
    native: &NativeCard,
    problems: &mut Problems,
    diseases: &[NciDisease],
    arms: &[NciArmRecord],
) -> TrialCard {
    TrialCard {
        id: Identifier::new(biodata::text!("nci"), row.nci_id.clone()),
        secondary_ids: Box::new([row.nct_id.into()]),
        title: native.title.as_ref().map(|text| text.as_str().into()),
        status: native.status.as_ref().map(|text| text.as_str().into()),
        lifecycle_status: native
            .status
            .as_ref()
            .and_then(|text| lifecycle(text.as_str())),
        phases: phases(native.phase.as_ref()).into(),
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
        brief_summary: problems.optional(
            "brief_summary",
            native.summary.as_deref().map(Markdown::new),
        ),
        url: record_url(Source::Nci, RecordKind::Trial, row.nci_id.as_str())
            .unwrap_or_default()
            .into(),
    }
}

// NCI publishes the shared lifecycle equivalents for its CTEP labels.
// https://dctd.cancer.gov/research/ctep-trials/trial-development/trial-status-information.pdf
fn lifecycle(native: &str) -> Option<TrialLifecycleStatus> {
    match native.parse::<NciStatusFilter>() {
        Ok(NciStatusFilter::Active) => Some(TrialLifecycleStatus::Recruiting),
        Ok(
            NciStatusFilter::ClosedToAccrual
            | NciStatusFilter::ClosedToAccrualAndIntervention
            | NciStatusFilter::Complete,
        ) => Some(TrialLifecycleStatus::ActiveNotRecruiting),
        Ok(
            NciStatusFilter::TemporarilyClosedToAccrual
            | NciStatusFilter::TemporarilyClosedToAccrualAndIntervention,
        ) => Some(TrialLifecycleStatus::Suspended),
        Ok(NciStatusFilter::AdministrativelyComplete) => Some(TrialLifecycleStatus::Terminated),
        Ok(NciStatusFilter::EnrollingByInvitation) => {
            Some(TrialLifecycleStatus::EnrollingByInvitation)
        }
        Ok(NciStatusFilter::Withdrawn) => Some(TrialLifecycleStatus::Withdrawn),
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
