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
            medicinalproduct: r.product_name.clone(),
            role: r.role.clone(),
            role_label: label(DRUG_ROLE, r.role.as_deref()),
            indication: r.indication.clone(),
            drugadministrationroute: r.administration_route.clone(),
            drugauthorizationnumb: r.authorization_number.clone(),
            drugbatchnumb: r.batch_number.clone(),
            drugcumulativedosagenumb: r.cumulative_dose.clone(),
            drugcumulativedosageunit: r.cumulative_dose_unit.clone(),
            drugdosageform: r.dose_form.clone(),
            drugdosagetext: r.dosage_text.clone(),
            drugenddate: r.end_date.clone(),
            drugenddateformat: r.end_date_format.clone(),
            drugintervaldosagedefinition: r.dose_interval_definition.clone(),
            drugintervaldosageunitnumb: r.dose_interval_unit_number.clone(),
            drugrecurreadministration: r.readministration_result.clone(),
            drugseparatedosagenumb: r.separate_dose_count.clone(),
            drugstartdate: r.start_date.clone(),
            drugstartdateformat: r.start_date_format.clone(),
            drugstructuredosagenumb: r.structured_dose.clone(),
            drugstructuredosageunit: r.structured_dose_unit.clone(),
            drugtreatmentduration: r.treatment_duration.clone(),
            drugtreatmentdurationunit: r.treatment_duration_unit.clone(),
            actiondrug: r.action_taken.clone(),
            actiondrug_label: label(ACTION_TAKEN, r.action_taken.as_deref()),
            drugadditional: r.additional_information.clone(),
            identity_counts: counts(r.identifiers.as_ref()),
            unmapped_codes: {
                let mut out = Vec::new();
                super::unmapped_code("patient.drug.role", DRUG_ROLE, r.role.as_deref(), &mut out);
                super::unmapped_code(
                    "patient.drug.action_taken",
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
