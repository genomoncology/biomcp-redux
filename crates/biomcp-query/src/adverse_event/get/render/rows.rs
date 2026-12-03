use biodata::{FaersDrug, FaersReaction};
use biomcp_adapters::{
    NativePositions,
    faers::words::{ACTION_TAKEN, DRUG_ROLE, REACTION_OUTCOME, label},
};
use biomcp_types::{
    AdverseEventDrug, AdverseEventGet, AdverseEventIdentityCounts, AdverseEventReaction,
};
pub(super) fn drugs(
    q: &AdverseEventGet,
    rows: &[FaersDrug],
    positions: Option<&NativePositions>,
) -> Box<[AdverseEventDrug]> {
    NativePositions::enumerate(rows, positions)
        .filter(|(index, _)| {
            *index >= q.section_offset()
                && *index < q.section_offset().saturating_add(q.section_limit())
        })
        .map(|(index, r)| AdverseEventDrug {
            index,
            product_name: r.product_name.clone(),
            role: r.role.clone(),
            role_label: label(DRUG_ROLE, r.role.as_deref()),
            indication: r.indication.clone(),
            administration_route: r.administration_route.clone(),
            authorization_number: r.authorization_number.clone(),
            batch_number: r.batch_number.clone(),
            cumulative_dose: r.cumulative_dose.clone(),
            cumulative_dose_unit: r.cumulative_dose_unit.clone(),
            dose_form: r.dose_form.clone(),
            dosage_text: r.dosage_text.clone(),
            end_date: r.end_date.clone(),
            end_date_format: r.end_date_format.clone(),
            dose_interval_definition: r.dose_interval_definition.clone(),
            dose_interval_unit_number: r.dose_interval_unit_number.clone(),
            readministration_result: r.readministration_result.clone(),
            separate_dose_count: r.separate_dose_count.clone(),
            start_date: r.start_date.clone(),
            start_date_format: r.start_date_format.clone(),
            structured_dose: r.structured_dose.clone(),
            structured_dose_unit: r.structured_dose_unit.clone(),
            treatment_duration: r.treatment_duration.clone(),
            treatment_duration_unit: r.treatment_duration_unit.clone(),
            action_taken: r.action_taken.clone(),
            action_taken_label: label(ACTION_TAKEN, r.action_taken.as_deref()),
            additional_information: r.additional_information.clone(),
            identity_counts: counts(r.identifiers.as_ref()),
            unmapped_codes: {
                let mut out = Vec::new();
                super::unmapped_code(
                    "patient.drug.drugcharacterization",
                    DRUG_ROLE,
                    r.role.as_deref(),
                    &mut out,
                );
                super::unmapped_code(
                    "patient.drug.actiondrug",
                    ACTION_TAKEN,
                    r.action_taken.as_deref(),
                    &mut out,
                );
                out.into()
            },
        })
        .collect()
}
fn counts(r: Option<&biodata::FaersIdentifiers>) -> AdverseEventIdentityCounts {
    AdverseEventIdentityCounts {
        unii: r.and_then(|v| v.unii.as_ref()).map(|v| v.len() as u32),
        rxcui: r.and_then(|v| v.rxcui.as_ref()).map(|v| v.len() as u32),
        product_ndc: r
            .and_then(|v| v.product_ndc.as_ref())
            .map(|v| v.len() as u32),
        package_ndc: r
            .and_then(|v| v.package_ndc.as_ref())
            .map(|v| v.len() as u32),
        spl_id: r.and_then(|v| v.spl_id.as_ref()).map(|v| v.len() as u32),
        spl_set_id: r
            .and_then(|v| v.spl_set_id.as_ref())
            .map(|v| v.len() as u32),
        application_number: r
            .and_then(|v| v.application_number.as_ref())
            .map(|v| v.len() as u32),
    }
}
pub(super) fn reactions(
    q: &AdverseEventGet,
    rows: &[FaersReaction],
    positions: Option<&NativePositions>,
) -> Box<[AdverseEventReaction]> {
    NativePositions::enumerate(rows, positions)
        .filter(|(index, _)| {
            *index >= q.section_offset()
                && *index < q.section_offset().saturating_add(q.section_limit())
        })
        .map(|(index, r)| AdverseEventReaction {
            index,
            term: r.term.clone(),
            vocabulary_version: r.vocabulary_version.clone(),
            outcome: r.outcome.clone(),
            outcome_label: label(REACTION_OUTCOME, r.outcome.as_deref()),
            unmapped_codes: {
                let mut out = Vec::new();
                super::unmapped_code(
                    "patient.reaction.reactionoutcome",
                    REACTION_OUTCOME,
                    r.outcome.as_deref(),
                    &mut out,
                );
                out.into()
            },
        })
        .collect()
}
