//! Streamed per-drug accumulator: keeps only counts and winning trials in memory.
use super::NciNames;
use super::arms::ArmRole;
use super::matcher::DrugMatcher;
use super::note::{NoteCtx, build_note, is_open_status, phase_info, status_order};
use biodata::NctId;
use biomcp_types::{TrialDrugStage, TrialStageRef};

/// Most conditions carried on each stage row, matching `TrialHeader::NAME_LIMIT`.
const CONDITION_LIMIT: usize = 3;
/// Most other names carried on each stage row; all are searched.
const NAME_LIMIT: usize = 8;

/// One trial snapshot extracted while streaming a study.
pub(super) struct TrialMeta {
    pub(super) nct_id: NctId,
    pub(super) phase_rank: u8,
    pub(super) phase_label: Box<str>,
    pub(super) status: Option<Box<str>>,
    pub(super) status_rank: u8,
    pub(super) open: bool,
    pub(super) withdrawn: bool,
    pub(super) sponsor: Option<Box<str>>,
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
            conditions,
        }
    }
}

#[derive(Clone)]
struct TrialPick {
    nct_id: NctId,
    phase_rank: u8,
    phase_label: Box<str>,
    status: Option<Box<str>>,
    status_rank: u8,
    open: bool,
    sponsor: Option<Box<str>>,
    conditions: Box<[Box<str>]>,
    added_with: Vec<Box<str>>,
}

impl TrialPick {
    fn from_meta(meta: &TrialMeta, added_with: Vec<Box<str>>) -> Self {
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

    fn url(&self) -> Box<str> {
        format!("https://clinicaltrials.gov/study/{}", self.nct_id).into()
    }

    fn into_ref(self) -> TrialStageRef {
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

/// Bounded state kept per asked drug while registry pages stream past.
pub(super) struct DrugAcc {
    pub(super) name: Box<str>,
    names_searched: Box<[Box<str>]>,
    more_names_searched: Option<u64>,
    nci: NciNames,
    pub(super) matcher: DrugMatcher,
    pub(super) unread: bool,
    pub(super) group_matched: u64,
    trials: u64,
    open_trials: u64,
    withdrawn: u64,
    background: u64,
    comparator: u64,
    best_tested: Option<TrialPick>,
    best_open: Option<TrialPick>,
    best_unsettled: Option<TrialPick>,
    best_withdrawn: Option<TrialPick>,
    best_withdrawn_unsettled: Option<TrialPick>,
}

impl DrugAcc {
    /// `names` are those searched, the one asked for first.
    pub(super) fn new(names: &[Box<str>], nci: NciNames, matcher: DrugMatcher) -> Self {
        Self {
            name: names.first().cloned().unwrap_or_default(),
            names_searched: names.iter().skip(1).take(NAME_LIMIT).cloned().collect(),
            more_names_searched: names
                .len()
                .checked_sub(NAME_LIMIT + 1)
                .filter(|more| *more > 0)
                .map(|more| more as u64),
            nci,
            matcher,
            unread: false,
            group_matched: 0,
            trials: 0,
            open_trials: 0,
            withdrawn: 0,
            background: 0,
            comparator: 0,
            best_tested: None,
            best_open: None,
            best_unsettled: None,
            best_withdrawn: None,
            best_withdrawn_unsettled: None,
        }
    }

    pub(super) fn record(&mut self, meta: &TrialMeta, role: ArmRole) {
        if meta.withdrawn {
            match role {
                ArmRole::Tested { added_with } => {
                    self.withdrawn += 1;
                    update_best(
                        &mut self.best_withdrawn,
                        TrialPick::from_meta(meta, added_with),
                    );
                }
                ArmRole::NotSettled => {
                    self.withdrawn += 1;
                    update_best(
                        &mut self.best_withdrawn_unsettled,
                        TrialPick::from_meta(meta, Vec::new()),
                    );
                }
                ArmRole::Background | ArmRole::ComparedWith => {}
            }
            return;
        }
        match role {
            ArmRole::Tested { added_with } => {
                self.trials += 1;
                let pick = TrialPick::from_meta(meta, added_with);
                if meta.open {
                    self.open_trials += 1;
                    update_best(&mut self.best_open, pick.clone());
                }
                update_best(&mut self.best_tested, pick);
            }
            ArmRole::NotSettled => {
                update_best(
                    &mut self.best_unsettled,
                    TrialPick::from_meta(meta, Vec::new()),
                );
            }
            ArmRole::Background => self.background += 1,
            ArmRole::ComparedWith => self.comparator += 1,
        }
    }

    pub(super) fn into_row(self) -> TrialDrugStage {
        let tested_rank = self.best_tested.as_ref().map(|pick| pick.phase_rank);
        let enrolled_unsettled = self.best_unsettled.is_some();
        let unsettled_higher_phase = self
            .best_unsettled
            .filter(|pick| tested_rank.is_none_or(|rank| pick.phase_rank > rank))
            .or_else(|| {
                (self.best_tested.is_none() && self.best_withdrawn.is_none())
                    .then_some(self.best_withdrawn_unsettled)
                    .flatten()
            })
            .map(TrialPick::into_ref);
        let need_open_ref =
            self.open_trials > 0 && self.best_tested.as_ref().is_some_and(|pick| !pick.open);
        let open_trial = need_open_ref
            .then_some(self.best_open)
            .flatten()
            .map(TrialPick::into_ref);
        let shown = self.best_tested.or_else(|| {
            unsettled_higher_phase
                .is_none()
                .then_some(self.best_withdrawn)
                .flatten()
        });
        let named = self.trials + self.background + self.comparator;
        let only_withdrawn = self.withdrawn > 0 && named == 0 && !enrolled_unsettled;
        let note = build_note(&NoteCtx {
            unread: self.unread,
            nci: &self.nci,
            trials: self.trials,
            withdrawn: self.withdrawn,
            shows_withdrawn: self.trials == 0 && shown.is_some(),
            only_withdrawn,
            has_unsettled: unsettled_higher_phase.is_some(),
            background: self.background,
            comparator: self.comparator,
            group_matched: self.group_matched,
        });
        match shown {
            Some(best) => {
                let url = best.url();
                TrialDrugStage {
                    name: self.name,
                    names_searched: self.names_searched,
                    more_names_searched: self.more_names_searched,
                    highest_phase: Some(best.phase_label),
                    trial: Some(best.nct_id),
                    url: Some(url),
                    status: best.status,
                    registered_sponsor: best.sponsor,
                    conditions: best.conditions,
                    added_with: best.added_with.into(),
                    trials: self.trials,
                    open_trials: self.open_trials,
                    open_trial,
                    unsettled_higher_phase,
                    note,
                }
            }
            None => TrialDrugStage {
                name: self.name,
                names_searched: self.names_searched,
                more_names_searched: self.more_names_searched,
                highest_phase: None,
                trial: None,
                url: None,
                status: None,
                registered_sponsor: None,
                conditions: Box::default(),
                added_with: Box::default(),
                trials: 0,
                open_trials: 0,
                open_trial: None,
                unsettled_higher_phase,
                note,
            },
        }
    }
}

fn update_best(slot: &mut Option<TrialPick>, candidate: TrialPick) {
    if slot
        .as_ref()
        .is_none_or(|current| candidate.rank_key() > current.rank_key())
    {
        *slot = Some(candidate);
    }
}
