//! The one place that decides a drug's role in a trial by comparing all arms.
use super::super::drugs::arm::{is_comparator_kind, strip_type_prefix};
use super::interventions::{ActiveComp, InterventionInput};
use super::matcher::DrugMatcher;
use super::names::{is_placebo, single_keys};
use crate::ncit::joined_name;
use std::collections::BTreeSet;

/// What a trial's arms establish about one asked drug.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum ArmRole {
    Tested {
        added_with: Vec<Box<str>>,
    },
    Background,
    ComparedWith,
    NotSettled,
    /// The drug alone and in combination, without a clear comparison.
    AloneAndCombined,
}

pub(super) struct ArmInput<'a> {
    pub(super) kind: Option<&'a str>,
    pub(super) label: Option<&'a str>,
    pub(super) intervention_names: &'a [Box<str>],
}

struct ArmSummary<'a> {
    kind: Option<&'a str>,
    has_drug: bool,
    only_with_radiation: bool,
    has_placebo: bool,
    /// What the registry files as a drug.
    comps: Vec<&'a ActiveComp>,
    /// What else the arm gives, of any type, placebo and the drug itself aside.
    others: BTreeSet<&'a str>,
    /// An experimental arm that gets the drug and nothing else.
    tested_alone: bool,
}

/// Classify one drug in one study from its pre-tokenized titles/arm-labels, arms and interventions.
pub(super) fn classify(
    text_tokens: &[Vec<String>],
    arms: &[ArmInput<'_>],
    interventions: &[InterventionInput<'_>],
    matcher: &DrugMatcher,
) -> Option<ArmRole> {
    let named = interventions
        .iter()
        .any(|intr| matcher.matches_intervention(intr));
    if !named && !matcher.holds_parts(&interventions.iter().collect::<Vec<_>>()) {
        return matcher.named_in(text_tokens).then_some(ArmRole::NotSettled);
    }
    let summaries: Vec<_> = arms
        .iter()
        .map(|arm| summarize_arm(arm, interventions, matcher))
        .collect();
    let with_drug: Vec<_> = summaries.iter().filter(|a| a.has_drug).collect();
    if with_drug.is_empty() {
        // Parts that no arm gives together are not the combination.
        return (named || matcher.named_in(text_tokens)).then_some(ArmRole::NotSettled);
    }
    // 1. Experimental arms can test the drug alone and in combination even
    // when all arms get it. A placebo comparator can list its placebo by substance.
    let in_every_arm = with_drug.len() == summaries.len();
    let only_experimental = with_drug.iter().all(|arm| arm.kind == Some("EXPERIMENTAL"));
    if with_drug.iter().any(|arm| arm.tested_alone) {
        if !only_experimental
            && with_drug.iter().any(|arm| {
                !arm.others.is_empty()
                    && arm.kind != Some("PLACEBO_COMPARATOR")
                    && (in_every_arm || arm.kind != Some("EXPERIMENTAL"))
            })
        {
            return Some(ArmRole::AloneAndCombined);
        }
        return Some(ArmRole::Tested {
            added_with: Vec::new(),
        });
    }
    let has_comparator = summaries
        .iter()
        .any(|a| is_comparator_kind(a.kind) || a.has_placebo);

    // 2. In every arm of a multi-arm trial.
    let differ = summaries.windows(2).any(|pair| match pair {
        [one, next] => one.others != next.others,
        _ => false,
    });
    if in_every_arm && differ && has_comparator {
        return Some(ArmRole::Background);
    }
    // An accompanying drug listed only under radiation cannot establish a test of that drug.
    if with_drug.iter().all(|arm| arm.only_with_radiation) {
        return Some(ArmRole::NotSettled);
    }
    if summaries.len() >= 2 && in_every_arm {
        return Some(every_arm_role(&summaries, &with_drug, differ, matcher));
    }
    // 3. Only active drug against placebo, sham or no intervention, whatever the arm is called.
    if sole_active_against_blank(&summaries, matcher) {
        return Some(ArmRole::Tested {
            added_with: Vec::new(),
        });
    }
    // 4. Only in comparator arms (when an experimental arm exists).
    if with_drug.iter().all(|a| is_comparator_kind(a.kind)) {
        return Some(
            if summaries.iter().any(|a| a.kind == Some("EXPERIMENTAL")) {
                ArmRole::ComparedWith
            } else {
                ArmRole::NotSettled
            },
        );
    }
    // 5. Only in experimental arms.
    if only_experimental {
        let bg = background_keys(&summaries);
        return Some(ArmRole::Tested {
            added_with: minimal_co_drugs(&with_drug, matcher, &bg),
        });
    }
    Some(ArmRole::NotSettled)
}

/// The drug is in every arm, so what else differs between the arms is what is studied. If nothing
/// does, it is the drug itself: its dose, its order, or its later start after placebo.
fn every_arm_role(
    summaries: &[ArmSummary<'_>],
    with_drug: &[&ArmSummary<'_>],
    differ: bool,
    matcher: &DrugMatcher,
) -> ArmRole {
    let experimental = summaries.iter().all(|a| a.kind == Some("EXPERIMENTAL"));
    let alone = |arm: &ArmSummary<'_>| arm.comps.iter().all(|comp| matcher.is_own(&comp.keys));
    if differ {
        return if experimental && summaries.iter().any(alone) {
            ArmRole::Tested {
                added_with: Vec::new(),
            }
        } else {
            ArmRole::NotSettled
        };
    }
    if experimental || summaries.iter().all(alone) {
        ArmRole::Tested {
            added_with: minimal_co_drugs(with_drug, matcher, &BTreeSet::new()),
        }
    } else {
        ArmRole::NotSettled
    }
}

fn summarize_arm<'a>(
    arm: &ArmInput<'a>,
    interventions: &'a [InterventionInput<'a>],
    matcher: &DrugMatcher,
) -> ArmSummary<'a> {
    let linked = linked_interventions(arm, interventions);
    let is_drug = |intr: &InterventionInput<'_>| {
        matcher.matches_directly(intr) || matcher.matches_radiation_name(intr)
    };
    // "SBRT + osimertinib" of the type RADIATION gives osimertinib and something else.
    let (in_parts, whole): (Vec<_>, Vec<_>) = linked.iter().copied().partition(|intr| {
        !intr.comps.is_empty()
            && !matcher.matches_radiation_name(intr)
            && (intr.is_filed_as_drug() || is_drug(intr))
    });
    let parts = in_parts.iter().flat_map(|intr| &intr.comps);
    let rest = whole.iter().filter(|intr| !is_drug(intr));
    let direct = linked.iter().any(|intr| is_drug(intr)) || matcher.holds_parts(&linked);
    let only_with_radiation = !direct && linked.iter().any(|intr| matcher.radiation_alias(intr));
    ArmSummary {
        kind: arm.kind,
        has_drug: direct || only_with_radiation,
        only_with_radiation,
        tested_alone: arm.kind == Some("EXPERIMENTAL")
            && direct
            && linked.iter().all(|intr| is_only_drug(intr, matcher)),
        has_placebo: linked.iter().any(|intr| intr.name.is_some_and(is_placebo)),
        others: parts
            .filter(|comp| !matcher.is_own(&comp.keys))
            .map(|comp| comp.key.as_str())
            .chain(rest.map(|intr| intr.joined.as_str()))
            .filter(|key| !key.is_empty())
            .collect(),
        comps: linked
            .iter()
            .filter(|intr| intr.is_filed_as_drug())
            .flat_map(|intr| &intr.comps)
            .collect(),
    }
}

/// A class can list its drugs as aliases, and a combination its parts. Only an NCI-confirmed
/// radiopharmaceutical can stand alone by a radiation alias. A placebo for an added drug marks
/// the control arm of that drug.
fn is_only_drug(intr: &InterventionInput<'_>, matcher: &DrugMatcher) -> bool {
    let named = |comp: &ActiveComp| matcher.is_own(&single_keys(&comp.display));
    matcher.matches_radiation_name(intr) || (!intr.comps.is_empty() && intr.comps.iter().all(named))
}

fn linked_interventions<'a>(
    arm: &ArmInput<'_>,
    interventions: &'a [InterventionInput<'a>],
) -> Vec<&'a InterventionInput<'a>> {
    let arm_names: BTreeSet<String> = arm
        .intervention_names
        .iter()
        .flat_map(|name| [joined_name(name), joined_name(strip_type_prefix(name))])
        .filter(|k| !k.is_empty())
        .collect();
    interventions
        .iter()
        .filter(|intr| {
            arm.label
                .is_some_and(|label| intr.arm_labels.iter().any(|l| l.as_ref() == label))
                || intr
                    .name
                    .is_some_and(|name| arm_names.contains(&joined_name(name)))
        })
        .collect()
}

fn is_blank_type(kind: Option<&str>) -> bool {
    matches!(
        kind,
        Some("PLACEBO_COMPARATOR" | "SHAM_COMPARATOR" | "NO_INTERVENTION")
    )
}
fn sole_active_against_blank(summaries: &[ArmSummary<'_>], matcher: &DrugMatcher) -> bool {
    let blank: Vec<_> = summaries.iter().filter(|a| is_blank_type(a.kind)).collect();
    let non_blank: Vec<_> = summaries
        .iter()
        .filter(|a| !is_blank_type(a.kind))
        .collect();
    if blank.is_empty() || non_blank.is_empty() || !non_blank.iter().all(|a| a.has_drug) {
        return false;
    }
    let blank_keys: BTreeSet<&str> = blank
        .iter()
        .flat_map(|a| {
            a.comps
                .iter()
                .flat_map(|c| c.keys.iter().map(String::as_str))
        })
        .collect();
    non_blank.iter().all(|arm| {
        arm.comps.iter().all(|comp| {
            matcher.is_own(&comp.keys) || comp.keys.iter().any(|k| blank_keys.contains(k.as_str()))
        })
    })
}
fn background_keys(summaries: &[ArmSummary<'_>]) -> BTreeSet<String> {
    let mut bg = BTreeSet::new();
    for arm in summaries
        .iter()
        .filter(|a| is_comparator_kind(a.kind) || a.has_placebo)
    {
        for comp in &arm.comps {
            bg.extend(comp.keys.iter().cloned());
        }
    }
    if summaries.len() >= 2 {
        let mut iter = summaries.iter().map(|arm| {
            arm.comps
                .iter()
                .map(|c| c.key.clone())
                .filter(|k| !k.is_empty())
                .collect::<BTreeSet<_>>()
        });
        if let Some(first) = iter.next() {
            bg.extend(iter.fold(first, |acc, set| acc.intersection(&set).cloned().collect()));
        }
    }
    bg
}
fn minimal_co_drugs(
    arms: &[&ArmSummary<'_>],
    matcher: &DrugMatcher,
    bg_keys: &BTreeSet<String>,
) -> Vec<Box<str>> {
    let mut best: Option<Vec<Box<str>>> = None;
    for arm in arms {
        let (mut seen, mut others) = (BTreeSet::new(), Vec::new());
        for comp in &arm.comps {
            let is_self = matcher.is_own(&comp.keys);
            let is_bg = comp.keys.iter().any(|k| bg_keys.contains(k));
            if !is_self && !is_bg && seen.insert(comp.key.clone()) {
                others.push(comp.display.clone());
            }
        }
        if best.as_ref().is_none_or(|prev| others.len() < prev.len()) {
            best = Some(others);
        }
    }
    best.unwrap_or_default()
}
