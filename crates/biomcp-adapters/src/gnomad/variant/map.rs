//! Map nullable measurements without changing source allele or cohort identity.
use super::{CohortFrequency, Derivation, Group, Subset, Va, Variant, raw};
use crate::{Mapped, Refusal, mapped::Problems, raw::Field};
use biomcp_types::Source;

pub(super) fn variant(value: Option<Field<raw::Variant>>, id: &str) -> Mapped<Option<Variant>> {
    let mut problems = Problems {
        source: Source::Gnomad,
        record: crate::mapped::record(id),
        list: Vec::new(),
    };
    let mut refusals = crate::Refusal::None;
    let value = value.and_then(|value| {
        let Some(value) = problems.field("variant_id", Some(value)) else {
            refusals = crate::Refusal::Refused;
            return None;
        };
        if value.variant_id.as_str() != id {
            refusals = crate::Refusal::Refused;
            return problems.required("variant_id", None);
        }
        Some(Variant {
            variant_id: value.variant_id,
            exome: subset(value.exome, "exome", &mut problems, &mut refusals),
            genome: subset(value.genome, "genome", &mut problems, &mut refusals),
            joint: subset(value.joint, "joint", &mut problems, &mut refusals),
            va: problems.field("va", value.va).map(|value| Va {
                exome: cohorts(value.exome, "va.exome", &mut problems),
                genome: cohorts(value.genome, "va.genome", &mut problems),
            }),
        })
    });
    Mapped {
        refusals,
        value,
        problems: problems.list,
    }
}

fn subset(
    value: Option<Field<raw::Subset>>,
    name: &str,
    problems: &mut Problems,
    refusals: &mut Refusal,
) -> Option<Subset> {
    let value = problems.field(name, value)?;
    let populations = populations(value.populations, name, problems, refusals);
    let field = format!("{name}.filters");
    let filters = problems.field(&field, value.filters).map(|values| {
        values
            .into_iter()
            .filter_map(|value| problems.field(&field, Some(value)))
            .collect()
    });
    let ac = problems.field(&format!("{name}.ac"), value.ac);
    let an = problems.field(&format!("{name}.an"), value.an);
    if ac.zip(an).is_some_and(|(ac, an)| ac > an) {
        problems.required::<()>(&format!("{name}.counts"), None);
    }
    Some(Subset {
        ac,
        an,
        homozygote_count: problems
            .field(&format!("{name}.homozygote_count"), value.homozygote_count),
        filters,
        populations,
    })
}

fn populations(
    value: Option<Field<Vec<Field<raw::Group>>>>,
    name: &str,
    problems: &mut Problems,
    refusals: &mut Refusal,
) -> Vec<Group> {
    let field = format!("{name}.populations");
    let Some(native_groups) = problems.field(&format!("{field}.id"), value) else {
        return Vec::new();
    };
    let mut identities = std::collections::BTreeMap::new();
    for group in native_groups.iter().filter_map(Field::as_ref) {
        *identities.entry(group.id.as_str().to_owned()).or_insert(0) += 1;
    }
    native_groups
        .into_iter()
        .enumerate()
        .filter_map(|(index, group)| {
            let group = problems.member(
                &format!("{field}.{index}.id"),
                group.value().ok_or(()),
                refusals,
            )?;
            let unique = identities.get(group.id.as_str()) == Some(&1);
            problems.member(
                &format!("{field}.{}.id", group.id),
                unique.then_some(()).ok_or(()),
                refusals,
            )?;
            let ac = problems.field(&format!("{field}.{}.ac", group.id), group.ac);
            let an = problems.field(&format!("{field}.{}.an", group.id), group.an);
            if ac.zip(an).is_some_and(|(ac, an)| ac > an) {
                problems.required::<()>(&format!("{field}.{}.counts", group.id), None);
            }
            Some(Group {
                ac,
                an,
                id: group.id,
            })
        })
        .collect()
}

fn cohorts(
    value: Option<Field<Vec<Field<raw::CohortFrequency>>>>,
    name: &str,
    problems: &mut Problems,
) -> Option<Vec<CohortFrequency>> {
    let value = problems.field(name, value)?;
    Some(
        value
            .into_iter()
            .filter_map(|value| {
                let value = problems.field(&format!("{name}.cohort.id"), Some(value))?;
                let derived_from = problems
                    .field(&format!("{name}.derivedFrom"), value.derived_from)
                    .map(|value| Derivation {
                        version: problems
                            .field(&format!("{name}.derivedFrom.version"), value.version)
                            .map(|value| value.as_str().to_owned()),
                    });
                Some(CohortFrequency {
                    derived_from,
                    focus_allele_count: problems.field(
                        &format!("{name}.focusAlleleCount"),
                        value.focus_allele_count,
                    ),
                    locus_allele_count: problems.field(
                        &format!("{name}.locusAlleleCount"),
                        value.locus_allele_count,
                    ),
                    cohort: super::Cohort {
                        id: value.cohort.id,
                    },
                })
            })
            .collect(),
    )
}
