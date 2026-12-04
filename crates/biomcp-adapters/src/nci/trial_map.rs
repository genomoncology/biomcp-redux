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
            brief_summary,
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
fn disease(row: raw::Disease, p: &mut Problems) -> biomcp_types::NciDisease {
    biomcp_types::NciDisease {
        name: p.source_field("diseases.name", row.name),
        nci_thesaurus_concept_id: row.nci_thesaurus_concept_id,
        inclusion_indicator: p.field("diseases.inclusion_indicator", row.inclusion_indicator),
        is_lead_disease: p.field("diseases.is_lead_disease", row.is_lead_disease),
        kind: p.fields("diseases.type", row.kind),
        parents: p.fields("diseases.parents", row.parents),
        synonyms: p.fields("diseases.synonyms", row.synonyms),
    }
}
fn intervention(row: raw::Intervention, p: &mut Problems) -> biomcp_types::NciIntervention {
    biomcp_types::NciIntervention {
        name: p.source_field("arms.interventions.name", row.name),
        description: p.field("arms.interventions.description", row.description),
        nci_thesaurus_concept_id: row.nci_thesaurus_concept_id,
        r#type: p.field("arms.interventions.type", row.r#type),
        category: p.field("arms.interventions.category", row.category),
        inclusion_indicator: p.field(
            "arms.interventions.inclusion_indicator",
            row.inclusion_indicator,
        ),
        parents: p.fields("arms.interventions.parents", row.parents),
        synonyms: p.fields("arms.interventions.synonyms", row.synonyms),
    }
}
#[cfg(feature = "fetch")]
fn outcome(row: raw::Outcome, p: &mut Problems) -> biomcp_types::NciOutcome {
    biomcp_types::NciOutcome {
        name: p.field("outcome_measures.name", row.name),
        description: p.field("outcome_measures.description", row.description),
        timeframe: p.field("outcome_measures.timeframe", row.timeframe),
        type_code: p.field("outcome_measures.type_code", row.type_code),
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
        result.push(biomcp_types::NciArmRecord::Arm {
            arm_index,
            data: biomcp_types::NciArm {
                name: p.field("arms.name", row.name),
                description: p.field("arms.description", row.description),
                r#type: p.field("arms.type", row.r#type),
            },
        });
        for (index, row) in p
            .field("arms.interventions", row.interventions)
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
