//! Streamed per-drug accumulator: keeps only counts and winning trials in memory.
use super::arms::ArmRole;
use super::codes::CodeTrials;
use super::interventions::InterventionInput;
use super::matcher::DrugMatcher;
use super::note::{NoteCtx, build_note};
use super::pick::{TrialMeta, TrialPick, update_best};
use super::wire::AskedNames;
use super::{DrugInput, NciNames};
use biomcp_fetch::{Leg, LegReport, RequestError};
use biomcp_types::{TrialDrugStage, TrialOtherForm};

/// Most other names carried on each stage row; all are searched.
const NAME_LIMIT: usize = 8;

/// Bounded state kept per asked drug while registry pages stream past.
pub(super) struct DrugAcc {
    pub(super) name: Box<str>,
    names_searched: Box<[Box<str>]>,
    more_names_searched: Option<u64>,
    nci: NciNames,
    /// Each form that only one source links to the drug, and the trials that give it alone.
    apart: Vec<(Box<str>, DrugMatcher, u64)>,
    radiation_names: Option<Vec<Box<str>>>,
    pub(super) radiation_check: Option<(LegReport, Option<RequestError>)>,
    pub(super) matcher: DrugMatcher,
    codes: CodeTrials,
    pub(super) unread: bool,
    pub(super) group_matched: u64,
    trials: u64,
    open_trials: u64,
    withdrawn: u64,
    background: u64,
    comparator: u64,
    unsettled: u64,
    best_tested: Option<TrialPick>,
    best_open: Option<TrialPick>,
    best_unsettled: Option<TrialPick>,
    best_mixed: Option<TrialPick>,
    best_withdrawn: Option<TrialPick>,
    best_withdrawn_unsettled: Option<TrialPick>,
}

impl DrugAcc {
    pub(super) fn new(asked: &AskedNames, input: &DrugInput, matcher: DrugMatcher) -> Self {
        let names = &asked.names;
        let nci = input.nci.clone();
        let apart = input
            .apart
            .iter()
            .map(|name| (name.clone(), DrugMatcher::new(&[name]), 0));
        Self {
            name: names.first().cloned().unwrap_or_default(),
            names_searched: names.iter().skip(1).take(NAME_LIMIT).cloned().collect(),
            more_names_searched: names
                .len()
                .checked_sub(NAME_LIMIT + 1)
                .filter(|more| *more > 0)
                .map(|more| more as u64),
            radiation_names: matches!(nci, NciNames::Found(_) | NciNames::NoEntry)
                .then(|| names.iter().take(asked.by_caller).cloned().collect()),
            radiation_check: None,
            nci,
            apart: apart.collect(),
            codes: CodeTrials::new(names, &asked.codes, &matcher),
            matcher,
            unread: false,
            group_matched: 0,
            trials: 0,
            open_trials: 0,
            withdrawn: 0,
            background: 0,
            comparator: 0,
            unsettled: 0,
            best_tested: None,
            best_open: None,
            best_unsettled: None,
            best_mixed: None,
            best_withdrawn: None,
            best_withdrawn_unsettled: None,
        }
    }

    /// Spend at most one request per drug, even across registry pages or a failed lookup.
    pub(super) fn check_radiation(
        &mut self,
        leg: &Leg<'_>,
        interventions: &[InterventionInput<'_>],
    ) {
        if self.radiation_names.is_some()
            && interventions
                .iter()
                .any(|intr| self.matcher.radiation_alias(intr))
            && let Some(names) = self.radiation_names.take()
        {
            leg.dependency(&crate::ncit::SPEC, leg.remaining() / 2, |nci| {
                let found = crate::ncit::radiopharmaceutical(nci, &names);
                self.matcher.radiopharmaceutical = found.unwrap_or(false);
                self.radiation_check = Some((nci.take_report(), found.err()));
            });
        }
    }

    /// Count a trial that gives a form which isn't counted as the drug, and not the drug.
    pub(super) fn count_apart(
        &mut self,
        meta: &TrialMeta,
        interventions: &[InterventionInput<'_>],
    ) {
        let gives = |drug: &DrugMatcher| interventions.iter().any(|i| drug.matches_directly(i));
        if meta.withdrawn || self.apart.is_empty() || gives(&self.matcher) {
            return;
        }
        if let Some((_, _, trials)) = self.apart.iter_mut().find(|(_, form, _)| gives(form)) {
            *trials += 1;
        }
    }

    pub(super) fn record(
        &mut self,
        meta: &TrialMeta,
        role: ArmRole,
        texts: &[Vec<String>],
        interventions: &[InterventionInput<'_>],
    ) {
        if let Some(role) = self.codes.pass(meta, role, texts, interventions) {
            self.count(meta, role);
        }
    }

    fn count(&mut self, meta: &TrialMeta, role: ArmRole) {
        if meta.withdrawn {
            match role {
                ArmRole::Tested { added_with } => {
                    self.withdrawn += 1;
                    update_best(
                        &mut self.best_withdrawn,
                        TrialPick::from_meta(meta, added_with),
                    );
                }
                ArmRole::NotSettled | ArmRole::AloneAndCombined => {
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
            ArmRole::NotSettled | ArmRole::AloneAndCombined => {
                self.unsettled += 1;
                let pick = TrialPick::from_meta(meta, Vec::new());
                if role == ArmRole::AloneAndCombined {
                    update_best(&mut self.best_mixed, pick.clone());
                }
                update_best(&mut self.best_unsettled, pick);
            }
            ArmRole::Background => self.background += 1,
            ArmRole::ComparedWith => self.comparator += 1,
        }
    }

    pub(super) fn into_row(mut self) -> TrialDrugStage {
        let settled = self.codes.settle();
        for (meta, role) in settled.counted {
            self.count(&meta, role);
        }
        TrialDrugStage {
            named_only_by: settled.named_only_by,
            trials_only_by_code: settled.trials_only_by_code,
            left_out_codes: settled.left_out_codes,
            ..self.counted_row(settled.trials_only_by_code.is_some())
        }
    }

    fn counted_row(self, left_out: bool) -> TrialDrugStage {
        let tested_rank = self.best_tested.as_ref().map(|pick| pick.phase_rank);
        let unsettled_same_phase = self
            .best_mixed
            .filter(|pick| pick.phase_rank > 0 && Some(pick.phase_rank) == tested_rank)
            .map(TrialPick::into_ref);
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
            left_out,
        });
        let apart = self.apart.into_iter().filter(|(_, _, trials)| *trials > 0);
        let row = TrialDrugStage {
            other_forms: apart
                .map(|(name, _, trials)| TrialOtherForm { name, trials })
                .collect(),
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
            named_only_by: Box::default(),
            trials: self.trials,
            trials_as_background: some_if_any(self.background),
            trials_as_comparator: some_if_any(self.comparator),
            trials_unsettled: some_if_any(self.unsettled),
            trials_only_by_code: None,
            left_out_codes: Box::default(),
            open_trials: self.open_trials,
            open_trial,
            unsettled_higher_phase,
            unsettled_same_phase,
            note,
        };
        let Some(best) = shown else {
            return row;
        };
        TrialDrugStage {
            url: Some(best.url()),
            highest_phase: Some(best.phase_label),
            trial: Some(best.nct_id),
            status: best.status,
            registered_sponsor: best.sponsor,
            conditions: best.conditions,
            added_with: best.added_with.into(),
            ..row
        }
    }
}

fn some_if_any(count: u64) -> Option<u64> {
    (count > 0).then_some(count)
}
