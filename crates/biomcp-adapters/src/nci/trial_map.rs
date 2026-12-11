//! Preserve native trial records while disclosing rejected fields.
use super::{Trial, trial_raw as raw};
use crate::mapped::Problems;
impl From<raw::Trial> for Trial {
    fn from(mut row: raw::Trial) -> Self {
        let mut p = Problems {
            source: biomcp_types::Source::Nci,
            record: row
                .nct_id
                .map_or_else(|| Some(row.nci_id.clone()), crate::mapped::record),
            list: Vec::new(),
        };
        let mut refusals = crate::Refusal::None;
        #[cfg(feature = "fetch")]
        let eligibility = p
            .field("eligibility", row.eligibility.take())
            .map(|v| v.map(&mut p, &mut refusals));
        let diseases: Vec<_> = p
            .records("diseases", row.diseases.take(), &mut refusals)
            .into_vec()
            .into_iter()
            .map(|v| disease(v, &mut p))
            .collect();
        #[cfg(feature = "fetch")]
        let outcomes = p
            .records(
                "outcome_measures",
                row.outcome_measures.take(),
                &mut refusals,
            )
            .into_vec()
            .into_iter()
            .map(|v| outcome(v, &mut p))
            .collect();
        let arms = arms(row.arms.take(), &mut p, &mut refusals);
        let brief_summary = p.field("brief_summary", row.brief_summary.take());
        let protocol = super::trial_protocol::protocol(
            &mut row,
            &mut p,
            &diseases,
            &arms,
            brief_summary.as_deref(),
        );
        Self {
            refusals,
            protocol,
            #[cfg(feature = "fetch")]
            nct_id: row.nct_id,
            diseases,
            #[cfg(feature = "fetch")]
            eligibility,
            #[cfg(feature = "fetch")]
            arms,
            #[cfg(feature = "fetch")]
            outcome_measures: outcomes,
            biomarkers: row.biomarkers,
            sites: row.sites,
            problems: p.list,
        }
    }
}
fn disease(row: raw::Disease, p: &mut Problems) -> biodata::TrialDisease {
    biodata::TrialDisease {
        name: p.source_field("diseases.name", row.name),
        ncit_id: row.nci_thesaurus_concept_id,
        inclusion: p.field("diseases.inclusion_indicator", row.inclusion_indicator),
        lead: p.field("diseases.is_lead_disease", row.is_lead_disease),
        kind: p.fields("diseases.type", row.kind),
        parents: p.fields("diseases.parents", row.parents),
        synonyms: p.fields("diseases.synonyms", row.synonyms),
    }
}
fn intervention(row: raw::Intervention, p: &mut Problems) -> biodata::TrialInterventionConcept {
    biodata::TrialInterventionConcept {
        name: p.source_field("arms.interventions.name", row.name),
        description: p.field("arms.interventions.description", row.description),
        ncit_id: row.nci_thesaurus_concept_id,
        kind: p.field("arms.interventions.type", row.r#type),
        category: p.field("arms.interventions.category", row.category),
        inclusion: p.field(
            "arms.interventions.inclusion_indicator",
            row.inclusion_indicator,
        ),
        parents: p.fields("arms.interventions.parents", row.parents),
        synonyms: p.fields("arms.interventions.synonyms", row.synonyms),
    }
}
/// NCI's outcome codes and the shared collection each names.
#[cfg(feature = "fetch")]
fn outcome_kind(code: &str) -> Option<biodata::TrialOutcomeKind> {
    use biodata::TrialOutcomeKind::{Other, Primary, Secondary};
    match code {
        "PRIMARY" => Some(Primary),
        "SECONDARY" => Some(Secondary),
        "OTHER_PRE_SPECIFIED" => Some(Other),
        _ => None,
    }
}
/// An outcome whose collection code is missing or new is kept, with NCI's code when published.
#[cfg(feature = "fetch")]
fn outcome(row: raw::Outcome, p: &mut Problems) -> biodata::TrialCodedOutcome {
    let kind_code = p.field("outcome_measures.type_code", row.type_code);
    biodata::TrialCodedOutcome {
        kind: kind_code.as_deref().and_then(outcome_kind),
        kind_code,
        measure: p.field("outcome_measures.name", row.name),
        description: p.field("outcome_measures.description", row.description),
        time_frame: p.field("outcome_measures.timeframe", row.timeframe),
    }
}
/// A listed arm type fills kind; any other type NCI publishes is kept as unlisted_kind.
fn arm(
    name: Option<crate::raw::Field<Box<str>>>,
    description: Option<crate::raw::Field<Box<str>>>,
    kind: Option<crate::raw::Field<Box<str>>>,
    p: &mut Problems,
) -> biodata::TrialCodedArm {
    let (kind, unlisted_kind) = crate::mapped::listed(p.field("arms.type", kind));
    biodata::TrialCodedArm {
        label: p.field("arms.name", name),
        kind,
        unlisted_kind,
        description: p.field("arms.description", description),
    }
}
fn arms(
    rows: Option<crate::raw::Field<Vec<crate::raw::Field<raw::Arm>>>>,
    p: &mut Problems,
    refusals: &mut crate::Refusal,
) -> Box<[biomcp_types::NciArmRecord]> {
    let mut result = Vec::new();
    for (index, row) in p.field("arms", rows).into_iter().flatten().enumerate() {
        let Some(row) = p.record("arms", row, refusals) else {
            continue;
        };
        let arm_index = index as u32;
        let interventions = row.interventions;
        result.push(biomcp_types::NciArmRecord::Arm {
            arm_index,
            data: arm(row.name, row.description, row.r#type, p),
        });
        for (index, row) in p
            .field("arms.interventions", interventions)
            .into_iter()
            .flatten()
            .enumerate()
        {
            let Some(row) = p.record("arms.interventions", row, refusals) else {
                continue;
            };
            result.push(biomcp_types::NciArmRecord::Intervention {
                arm_index,
                index: index as u32,
                data: intervention(row, p),
            });
        }
    }
    result.into()
}

fetch! {
use crate::mapped::push_problem;
use biomcp_fetch::Reply;
use biomcp_types::Source;
#[derive(serde::Deserialize)]
pub(super) struct Page {
    total: u64,
    data: Vec<crate::raw::Field<Trial>>,
}
// A malformed trial identity refuses that row, not the page; paging counts it as received.
impl From<Page> for super::Page {
    fn from(raw: Page) -> Self {
        let received = raw.data.len() as u32;
        let mut refusals = crate::Refusal::None;
        let mut problems = Vec::new();
        let mut data = Vec::new();
        for row in raw.data {
            match row.value().filter(|row| row.check().is_ok()) {
                Some(row) => {
                    refusals.include(row.refusals);
                    data.push(row);
                }
                None => {
                    refusals = crate::Refusal::Refused;
                    push_problem(&mut problems, Source::Nci, None, "identity");
                }
            }
        }
        Self {
            total: raw.total,
            received,
            data,
            refusals,
            problems,
        }
    }
}
}
