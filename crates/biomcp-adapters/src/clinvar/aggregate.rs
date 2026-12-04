//! Map the aggregate classifications on ClinVar records.
use super::map::{DOMAINS, attribution};
use crate::xml_element::Element;
use biodata::VariantRef;
use biomcp_decode::BadReply;
use biomcp_types::{AssertionCondition, AssertionDetail, AssertionKind, VariantAssertion};

pub(super) fn has_classification(class: Option<Element<'_>>) -> Result<bool, BadReply> {
    let Some(class) = class else {
        return Ok(false);
    };
    for (name, _) in DOMAINS {
        if class.child(name)?.is_some() {
            return Ok(true);
        }
    }
    Ok(false)
}
pub(super) fn aggregate(
    record: Element<'_>,
    class: Element<'_>,
    kind: AssertionKind,
    subject: VariantRef,
    conditions: Vec<AssertionCondition>,
    problems: &mut crate::mapped::Problems,
    refusals: &mut crate::Refusal,
) -> Result<Vec<VariantAssertion>, BadReply> {
    problems.record = record.attr("Accession")?.and_then(crate::mapped::record);
    let mut rows = Vec::new();
    for (name, domain) in DOMAINS {
        let Some(group) = class.child(name)? else {
            continue;
        };
        let descriptions = group.children("Description")?;
        for description in descriptions {
            let Some(label) = problems.text("description", Some(&description.text()?)) else {
                *refusals = crate::Refusal::Refused;
                continue;
            };
            let evaluated = description
                .attr("DateLastEvaluated")?
                .or(group.attr("DateLastEvaluated")?);
            let Some(attribution) = attribution(record, evaluated, None, kind, problems)? else {
                *refusals = crate::Refusal::Refused;
                continue;
            };
            let review = problems.text("review_status", group.value(&["ReviewStatus"])?.as_deref());
            let mut row_conditions = conditions.clone();
            if let Some(list) = group.child("ConditionList")? {
                for condition in super::detail::conditions(list, problems)? {
                    if !row_conditions.contains(&condition) {
                        row_conditions.push(condition);
                    }
                }
            }
            let detail = AssertionDetail {
                impact_therapies: problems.text(
                    "impact_therapies",
                    description.attr("DrugForTherapeuticAssertion")?.as_deref(),
                ),
                impact_assertion_type: problems.text(
                    "impact_assertion_type",
                    description.attr("ClinicalImpactAssertionType")?.as_deref(),
                ),
                impact_clinical_significance: problems.text(
                    "impact_clinical_significance",
                    description
                        .attr("ClinicalImpactClinicalSignificance")?
                        .as_deref(),
                ),
                conditions_missing: kind == AssertionKind::Rcv && row_conditions.is_empty(),
                conditions: row_conditions.into(),
                ..Default::default()
            };
            rows.push(crate::assertion::row(
                kind,
                domain,
                label,
                attribution,
                subject.clone(),
                detail,
                review,
            ));
        }
    }
    Ok(rows)
}
