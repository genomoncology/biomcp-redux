//! One trial as it streams past, and the better of two for a row.
use super::note::{is_open_status, phase_info, status_order};
use biodata::NctId;
use biomcp_types::TrialStageRef;

/// Most conditions carried on each stage row, matching `TrialHeader::NAME_LIMIT`.
const CONDITION_LIMIT: usize = 3;

/// One trial snapshot extracted while streaming a study.
#[derive(Clone)]
pub(super) struct TrialMeta {
    pub(super) nct_id: NctId,
    pub(super) phase_rank: u8,
    pub(super) phase_label: Box<str>,
    pub(super) status: Option<Box<str>>,
    pub(super) status_rank: u8,
    pub(super) open: bool,
    pub(super) withdrawn: bool,
    pub(super) sponsor: Option<Box<str>>,
    /// The lead sponsor and the collaborators.
    pub(super) sponsors: Box<[Box<str>]>,
    pub(super) conditions: Box<[Box<str>]>,
}

impl TrialMeta {
    pub(super) fn from_raw(
        nct_id: NctId,
        phases: &[Box<str>],
        status: Option<Box<str>>,
        sponsor: Option<Box<str>>,
        conditions: Vec<Box<str>>,
    ) -> Self {
        let (phase_rank, phase_label) = phase_info(phases);
        let open = status.as_deref().is_some_and(is_open_status);
        let withdrawn = status.as_deref() == Some("WITHDRAWN");
        let status_rank = status_order(status.as_deref());
        let conditions = conditions.into_iter().take(CONDITION_LIMIT).collect();
        Self {
            nct_id,
            phase_rank,
            phase_label,
            status,
            status_rank,
            open,
            withdrawn,
            sponsor,
            sponsors: Box::default(),
            conditions,
        }
    }
}

#[derive(Clone)]
pub(super) struct TrialPick {
    pub(super) nct_id: NctId,
    pub(super) phase_rank: u8,
    pub(super) phase_label: Box<str>,
    pub(super) status: Option<Box<str>>,
    pub(super) status_rank: u8,
    pub(super) open: bool,
    pub(super) sponsor: Option<Box<str>>,
    pub(super) conditions: Box<[Box<str>]>,
    pub(super) added_with: Vec<Box<str>>,
}

impl TrialPick {
    pub(super) fn from_meta(meta: &TrialMeta, added_with: Vec<Box<str>>) -> Self {
        Self {
            nct_id: meta.nct_id,
            phase_rank: meta.phase_rank,
            phase_label: meta.phase_label.clone(),
            status: meta.status.clone(),
            status_rank: meta.status_rank,
            open: meta.open,
            sponsor: meta.sponsor.clone(),
            conditions: meta.conditions.clone(),
            added_with,
        }
    }

    /// At the same phase, monotherapy beats combinations, and only then status and NCT ID.
    fn rank_key(&self) -> (u8, bool, u8, NctId) {
        (
            self.phase_rank,
            self.added_with.is_empty(),
            self.status_rank,
            self.nct_id,
        )
    }

    pub(super) fn url(&self) -> Box<str> {
        format!("https://clinicaltrials.gov/study/{}", self.nct_id).into()
    }

    pub(super) fn into_ref(self) -> TrialStageRef {
        let url = self.url();
        TrialStageRef {
            phase: Some(self.phase_label),
            trial: self.nct_id,
            url,
            status: self.status,
            registered_sponsor: self.sponsor,
            conditions: self.conditions,
            added_with: self.added_with.into(),
        }
    }
}

/// Keep the better of the trial held and a candidate.
pub(super) fn update_best(slot: &mut Option<TrialPick>, candidate: TrialPick) {
    if slot
        .as_ref()
        .is_none_or(|current| candidate.rank_key() > current.rank_key())
    {
        *slot = Some(candidate);
    }
}
