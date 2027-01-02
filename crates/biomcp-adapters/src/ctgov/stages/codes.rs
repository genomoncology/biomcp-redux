//! Codes such as CM-101, which two companies can give to two drugs. A trial that names a drug only
//! by a code counts when one of its sponsors also has a trial that names the drug itself.
use super::arms::ArmRole;
use super::interventions::InterventionInput;
use super::matcher::DrugMatcher;
use super::pick::TrialMeta;
use std::collections::BTreeSet;

/// The trials that name one drug only by a code, held back until every trial is read.
pub(super) struct CodeTrials {
    /// The drug's names that aren't NCI's codes.
    names: DrugMatcher,
    codes: Vec<(Box<str>, DrugMatcher)>,
    named: bool,
    /// Sponsors and collaborators of the trials that name the drug itself.
    sponsors: BTreeSet<Box<str>>,
    held: Vec<Held>,
}

struct Held {
    meta: TrialMeta,
    role: ArmRole,
    codes: Vec<Box<str>>,
}

/// What the held trials come to.
#[derive(Default)]
pub(super) struct Settled {
    /// Those that count.
    pub(super) counted: Vec<(TrialMeta, ArmRole)>,
    /// The codes of those that count, when no trial names the drug itself.
    pub(super) named_only_by: Box<[Box<str>]>,
    pub(super) trials_only_by_code: Option<u64>,
    pub(super) left_out_codes: Box<[Box<str>]>,
}

impl CodeTrials {
    /// `codes` are those of `names` that NCI types as code names, the caller's own names aside.
    pub(super) fn new(names: &[Box<str>], codes: &[Box<str>], all: &DrugMatcher) -> Self {
        let own = names.iter().filter(|name| !codes.contains(name));
        let own: Vec<_> = own.map(AsRef::as_ref).collect();
        let codes = codes.iter().map(|code| (code.clone(), all.only(&[code])));
        Self {
            names: all.only(&own),
            codes: codes.collect(),
            named: false,
            sponsors: BTreeSet::new(),
            held: Vec::new(),
        }
    }

    /// The role to count now, or nothing if the trial is held.
    pub(super) fn pass(
        &mut self,
        meta: &TrialMeta,
        role: ArmRole,
        texts: &[Vec<String>],
        interventions: &[InterventionInput<'_>],
    ) -> Option<ArmRole> {
        if self.codes.is_empty() {
            return Some(role);
        }
        if self.names.names_drug(texts, interventions) {
            self.named = true;
            self.sponsors.extend(meta.sponsors.iter().cloned());
            return Some(role);
        }
        let codes = self
            .codes
            .iter()
            .filter(|(_, code)| code.names_drug(texts, interventions))
            .map(|(name, _)| name.clone())
            .collect();
        self.held.push(Held {
            meta: meta.clone(),
            role,
            codes,
        });
        None
    }

    /// Which held trials count, and how many of the others test the drug if the code is its own.
    pub(super) fn settle(&mut self) -> Settled {
        let held = std::mem::take(&mut self.held);
        let (counts, mut left): (Vec<_>, Vec<_>) = held.into_iter().partition(|trial| {
            !self.named
                || trial
                    .meta
                    .sponsors
                    .iter()
                    .any(|s| self.sponsors.contains(s))
        });
        left.retain(|trial| {
            !trial.meta.withdrawn
                && !matches!(trial.role, ArmRole::Background | ArmRole::ComparedWith)
        });
        Settled {
            named_only_by: if self.named {
                Box::default()
            } else {
                self.stated(&counts)
            },
            trials_only_by_code: (!left.is_empty()).then_some(left.len() as u64),
            left_out_codes: self.stated(&left),
            counted: counts.into_iter().map(|t| (t.meta, t.role)).collect(),
        }
    }

    /// The codes that these trials give, in NCI's order.
    fn stated(&self, trials: &[Held]) -> Box<[Box<str>]> {
        let codes = self.codes.iter().map(|(name, _)| name);
        codes
            .filter(|name| trials.iter().any(|trial| trial.codes.contains(name)))
            .cloned()
            .collect()
    }
}
