//! Map publisher age numbers with their explicitly supplied units.
use crate::{mapped::Problems, raw::Field};
use biodata::{
    FiniteNumber, Text, TrialAgeBound, TrialCriterion, TrialEligibility, TrialSex,
    TrialStructuredEligibility, WithUnit,
};
use serde::Deserialize;
/// Structured fields and whole criteria from one record's eligibility object.
#[derive(Debug)]
pub(super) struct Sections {
    pub(super) structured: Option<TrialStructuredEligibility>,
    pub(super) criteria: Box<[TrialCriterion]>,
}
#[derive(Debug, Deserialize)]
pub(super) struct Eligibility {
    structured: Option<Field<Structured>>,
    unstructured: Option<Field<Vec<Field<Criterion>>>>,
}
#[derive(Debug, Deserialize)]
struct Structured {
    min_age: Option<Field<Text>>,
    max_age: Option<Field<Text>>,
    min_age_number: Option<Field<FiniteNumber>>,
    max_age_number: Option<Field<FiniteNumber>>,
    min_age_unit: Option<Field<Text>>,
    max_age_unit: Option<Field<Text>>,
    min_age_in_years: Option<Field<FiniteNumber>>,
    max_age_in_years: Option<Field<FiniteNumber>>,
    sex: Option<Field<Box<str>>>,
    accepts_healthy_volunteers: Option<Field<bool>>,
}
impl Eligibility {
    pub(super) fn map(self, p: &mut Problems, refusals: &mut crate::Refusal) -> Sections {
        Sections {
            structured: p
                .field("eligibility.structured", self.structured)
                .map(|s| s.map(p)),
            criteria: p
                .records("eligibility.unstructured", self.unstructured, refusals)
                .into_vec()
                .into_iter()
                .map(|v| v.map(p))
                .collect(),
        }
    }
}
impl Structured {
    /// A listed sex fills sex; any other value NCI publishes is kept as the structured record's
    /// unlisted_sex, so the shared eligibility's copy of that field stays empty.
    fn map(self, p: &mut Problems) -> TrialStructuredEligibility {
        let (sex, unlisted_sex) =
            crate::mapped::listed::<TrialSex>(p.field("eligibility.structured.sex", self.sex));
        TrialStructuredEligibility {
            eligibility: TrialEligibility {
                minimum_age: bound(p.field("eligibility.structured.min_age", self.min_age)),
                maximum_age: bound(p.field("eligibility.structured.max_age", self.max_age)),
                sex,
                unlisted_sex: None,
                healthy_volunteers: p.field(
                    "eligibility.structured.accepts_healthy_volunteers",
                    self.accepts_healthy_volunteers,
                ),
                criteria: None,
            },
            minimum_age_number: age(p, "min", self.min_age_number, self.min_age_unit),
            maximum_age_number: age(p, "max", self.max_age_number, self.max_age_unit),
            minimum_age_in_years: years(p, "min", self.min_age_in_years),
            maximum_age_in_years: years(p, "max", self.max_age_in_years),
            unlisted_sex,
        }
    }
}
/// NCI states an age limit as text, sentinels such as 999 Years included; it stays as published.
fn bound(value: Option<Text>) -> Option<TrialAgeBound> {
    value.map(|raw| TrialAgeBound::Source {
        raw: raw.as_str().into(),
    })
}
fn age(
    p: &mut Problems,
    bound: &str,
    number: Option<Field<FiniteNumber>>,
    unit: Option<Field<Text>>,
) -> Option<WithUnit<FiniteNumber>> {
    let supplied = unit.is_some();
    let unit = p.field(&format!("eligibility.structured.{bound}_age_unit"), unit);
    let value = p.field(
        &format!("eligibility.structured.{bound}_age_number"),
        number,
    )?;
    if supplied && unit.is_none() {
        return None;
    }
    Some(WithUnit { value, unit })
}
fn years(
    p: &mut Problems,
    bound: &str,
    number: Option<Field<FiniteNumber>>,
) -> Option<WithUnit<FiniteNumber>> {
    let value = p.field(
        &format!("eligibility.structured.{bound}_age_in_years"),
        number,
    )?;
    let unit = match "Years".parse() {
        Ok(unit) => unit,
        Err(_) => {
            p.required::<Text>("eligibility.structured.age_in_years_unit", None);
            return None;
        }
    };
    Some(WithUnit {
        value,
        unit: Some(unit),
    })
}

#[derive(Debug, Deserialize)]
struct Criterion {
    description: Option<Field<Box<str>>>,
    inclusion_indicator: Option<Field<bool>>,
    display_order: Option<Field<u32>>,
}
impl Criterion {
    fn map(self, p: &mut Problems) -> TrialCriterion {
        TrialCriterion {
            description: p.field("eligibility.unstructured.description", self.description),
            inclusion: p.field(
                "eligibility.unstructured.inclusion_indicator",
                self.inclusion_indicator,
            ),
            display_order: p.field("eligibility.unstructured.display_order", self.display_order),
        }
    }
}
