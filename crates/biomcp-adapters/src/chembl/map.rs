//! Map each native relation independently from its descriptive metadata.
use super::raw::Reference;
pub use super::records::{Indication, Mechanism, Molecule, molecule_card, molecule_header};
use crate::mapped::Problems;
use biodata::{
    Attribution, DrugDiseaseReference, DrugIdentity, DrugIndicationClaim, DrugNativeReference,
    DrugNativeTarget, DrugStage, DrugTargetRelation, Error, Text,
};
/// Keep native target identities and disclose rejected relation metadata.
pub fn targets(
    drug: &DrugIdentity,
    rows: Vec<Mechanism>,
) -> Result<crate::Mapped<Box<[DrugTargetRelation]>>, Error> {
    let mut records = Vec::new();
    let mut refusals = crate::Refusal::None;
    let mut rejected = Vec::new();
    for r in rows {
        let source_drug = source_drug(drug, &r.1)?;
        let r = r.0;
        refusals.include(r.refusals);
        let target_identity = r.target_identity();
        let mut problems = Problems {
            source: biomcp_types::Source::Chembl,
            record: crate::mapped::record(r.mec_id),
            list: r.problems,
        };
        let source = Text::new("chembl")?;
        let target = problems
            .optional("target_chembl_id", Some(target_identity))
            .flatten()
            .map(|id| DrugNativeTarget {
                namespace: source,
                id,
                label: None,
                url: None,
            });
        if problems
            .required("target_chembl_id", target.as_ref())
            .is_none()
        {
            rejected.extend(problems.list);
            refusals = crate::Refusal::Refused;
            continue;
        }
        let relation = match r.action_type.as_deref() {
            Some(value) => problems.checked_text("action_type", Some(value)),
            None if !problems
                .list
                .iter()
                .any(|p| p.field.as_ref() == "action_type") =>
            {
                Some(Text::new("mechanism")?)
            }
            None => None,
        };
        let mechanism = problems.text("mechanism_of_action", r.mechanism_of_action.as_deref());
        let references = references(
            r.mechanism_refs,
            "mechanism_refs",
            &mut problems,
            &mut refusals,
        );
        records.push(DrugTargetRelation::new(
            source_drug,
            None,
            target,
            relation,
            mechanism,
            references,
            attribution(r.mec_id.to_string())?,
        )?);
        rejected.extend(problems.list);
    }
    Ok(crate::Mapped {
        refusals,
        value: records.into(),
        problems: rejected,
    })
}
/// Keep disease identities, labels and native stage strings independently.
pub fn indications(
    drug: &DrugIdentity,
    rows: Vec<Indication>,
) -> Result<crate::Mapped<Box<[DrugIndicationClaim]>>, Error> {
    let mut records = Vec::new();
    let mut refusals = crate::Refusal::None;
    let mut rejected = Vec::new();
    for r in rows {
        let source_drug = source_drug(drug, &r.1)?;
        let r = r.0;
        refusals.include(r.refusals);
        let mut problems = Problems {
            source: biomcp_types::Source::Chembl,
            record: crate::mapped::record(r.drugind_id),
            list: r.problems,
        };
        let mut diseases = Vec::new();
        let indication = if r.efo_term.is_some() {
            problems.text("efo_term", r.efo_term.as_deref())
        } else {
            problems.text("mesh_heading", r.mesh_heading.as_deref())
        };
        for (namespace, id_field, id, label_field, label) in [
            ("EFO", "efo_id", r.efo_id, "efo_term", r.efo_term),
            ("MeSH", "mesh_id", r.mesh_id, "mesh_heading", r.mesh_heading),
        ] {
            let label = problems.text(label_field, label.as_deref());
            if let Some(id) = problems.checked_text(id_field, id.as_deref()) {
                diseases.push(DrugDiseaseReference {
                    namespace: Text::new(namespace)?,
                    id,
                    label,
                });
            }
        }
        let references = references(
            r.indication_refs,
            "indication_refs",
            &mut problems,
            &mut refusals,
        );
        records.push(DrugIndicationClaim {
            drug: source_drug,
            attribution: attribution(r.drugind_id.to_string())?,
            statement: biodata::DrugIndication {
                indication,
                disease_references: diseases.into(),
                stage: r.max_phase_for_ind.map(|value| DrugStage {
                    field: "max_phase_for_ind".into(),
                    value: value.into(),
                }),
                references,
                population: None,
                combination: Box::default(),
            },
        });
        rejected.extend(problems.list);
    }
    Ok(crate::Mapped {
        refusals,
        value: records.into(),
        problems: rejected,
    })
}
fn source_drug(drug: &DrugIdentity, molecule: &str) -> Result<DrugIdentity, Error> {
    let id = molecule.parse()?;
    if id == drug.id {
        return Ok(drug.clone());
    }
    Ok(DrugIdentity {
        id,
        namespace: drug.namespace.clone(),
        name: None,
        identity_level: biodata::DrugIdentityLevel::Unknown,
        r#type: None,
        url: None,
        version: None,
        effective_date: None,
        application_numbers: Box::default(),
        route: Box::default(),
    })
}

fn references(
    rows: Vec<Reference>,
    field: &str,
    problems: &mut Problems,
    refusals: &mut crate::Refusal,
) -> Box<[DrugNativeReference]> {
    let mut references = Vec::new();
    for r in rows {
        for problem in r.problems {
            crate::mapped::push_problem(
                &mut problems.list,
                problems.source,
                problems.record.clone(),
                &format!("{field}.{}", problem.field),
            );
        }
        let ref_type = problems.checked_text(&format!("{field}.ref_type"), r.ref_type.as_deref());
        if let Some(ref_type) = ref_type {
            references.push(DrugNativeReference {
                ref_type,
                ref_id: problems.checked_text(&format!("{field}.ref_id"), r.ref_id.as_deref()),
                ref_url: problems.checked_text(&format!("{field}.ref_url"), r.ref_url.as_deref()),
            });
        } else {
            *refusals = crate::Refusal::Refused;
        }
    }
    references.into()
}
fn attribution(record: String) -> Result<Attribution, Error> {
    Ok(Attribution {
        approved: None,
        published: None,
        source: Text::new("chembl")?,
        record: Some(Text::new(&record)?),
        version: None,
        release: None,
        submitter: None,
        evaluated: None,
        url: None,
    })
}
