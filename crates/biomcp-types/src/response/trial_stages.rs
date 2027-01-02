//! One row per asked drug: highest tested phase, backing trial, counts, and unsettled higher phase.
use biodata::NctId;
use serde::{Deserialize, Serialize};

/// How far each asked drug is in ClinicalTrials.gov trials, streamed page by page.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct TrialDrugStages {
    /// Which page of the drugs this is and, when there is more, the next call.
    pub page: String,
    /// Registry total of matched trials across the grouped searches.
    pub trials_matched: u64,
    /// Number of trial records read across the returned registry pages.
    pub trials_read: u64,
    /// Drugs touched by a registry page that could not be read; absent when complete.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub unread_drugs: Box<[Box<str>]>,
    /// What it means that only a code names a drug; there when a row on this page says so.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub codes_note: Option<Box<str>>,
    /// One row per asked drug, in the caller's order.
    #[cfg_attr(feature = "schema", schemars(extend("default" = [])))]
    pub items: Box<[TrialDrugStage]>,
}

/// How far one asked drug is in ClinicalTrials.gov trials whose arms settle that it is tested.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct TrialDrugStage {
    /// Drug name as asked (the first name before any `|`).
    pub name: Box<str>,
    /// Other names searched for this drug: the caller's and the NCI Thesaurus's, without `name`.
    /// At most eight are listed.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub names_searched: Box<[Box<str>]>,
    /// How many more names were searched than `names_searched` lists; absent when it lists all.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub more_names_searched: Option<u64>,
    /// Highest registered phase among trials that test this drug; absent when none is settled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub highest_phase: Option<Box<str>>,
    /// Trial that establishes `highest_phase`; absent when no trial is settled as testing it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trial: Option<NctId>,
    /// ClinicalTrials.gov link for `trial`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<Box<str>>,
    /// Registered overall status of `trial`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<Box<str>>,
    /// Lead sponsor registered on `trial`; may differ from the drug's owner.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub registered_sponsor: Option<Box<str>>,
    /// Registered conditions of `trial` (up to three).
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub conditions: Box<[Box<str>]>,
    /// Active drugs added together with this drug in the experimental arm of `trial`, when no
    /// experimental arm tests it alone against background or control.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub added_with: Box<[Box<str>]>,
    /// The codes by which this row's trials name the drug, when none names the drug itself. A code
    /// can stand for another drug.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub named_only_by: Box<[Box<str>]>,
    /// Trials read whose arms settle that this drug is tested.
    pub trials: u64,
    /// How many trials were read but not counted in `trials`, because the drug is only background
    /// in them: comparator arms get it too, and what else the arms get differs. Withdrawn ones
    /// aren't counted, as in `trials`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trials_as_background: Option<u64>,
    /// How many were not counted in `trials` because only comparator arms get the drug.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trials_as_comparator: Option<u64>,
    /// How many were not counted in `trials` because their arms don't settle the drug's role.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trials_unsettled: Option<u64>,
    /// How many trials were left out because they name the drug only by a code, and none of their
    /// sponsors has a trial that names the drug itself. They test the drug, or may do so, if the
    /// code is its own. Withdrawn ones aren't counted, as in `trials`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trials_only_by_code: Option<u64>,
    /// The codes that those trials give.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub left_out_codes: Box<[Box<str>]>,
    /// Salts and esters that only one source links to this drug, each with the trials that give it
    /// and not the drug. They aren't counted in `trials`; the call in `next` reads them.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub other_forms: Box<[TrialOtherForm]>,
    /// Open trials among `trials`.
    pub open_trials: u64,
    /// Highest-phase open trial testing this drug, shown when `open_trials > 0` and `trial` is
    /// not open, so the open count has its own trial.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub open_trial: Option<TrialStageRef>,
    /// Highest-phase trial whose arm role was not settled, shown when its phase is higher than
    /// `highest_phase` or when no trial is settled as testing this drug.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unsettled_higher_phase: Option<TrialStageRef>,
    /// A trial tied with the highest tested phase whose arms leave the drug's role unsettled.
    /// One experimental arm lists it alone and another arm lists it with another treatment.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unsettled_same_phase: Option<TrialStageRef>,
    /// What the row can't show: that no trial tests the drug, that NCI has no entry for its name, or
    /// that a source could not be read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<Box<str>>,
}

/// A salt or ester that isn't counted as the asked drug.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct TrialOtherForm {
    /// The form's name.
    pub name: Box<str>,
    /// Trials that give it and not the drug asked for; withdrawn ones aren't counted.
    pub trials: u64,
}

/// One trial backing a separate statement on a drug stage row (an open or unsettled trial).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct TrialStageRef {
    /// Registered trial phase.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phase: Option<Box<str>>,
    /// Trial NCT ID.
    pub trial: NctId,
    /// ClinicalTrials.gov link.
    pub url: Box<str>,
    /// Registered overall status.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<Box<str>>,
    /// Lead sponsor registered on this trial.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub registered_sponsor: Option<Box<str>>,
    /// Registered conditions of this trial (up to three).
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub conditions: Box<[Box<str>]>,
    /// Active drugs added together with this drug in the experimental arm of `trial`, when no
    /// experimental arm tests it alone against background or control.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub added_with: Box<[Box<str>]>,
}
