//! One registry record request with a typed protocol projection, checked against its requested identity before caching.
use biomcp_fetch::{Input, Read};
pub(super) mod arms;
mod dates;
mod eligibility;
mod identity;
mod posted;
pub(in crate::ctgov) use posted::why_stopped;
mod projection;
mod publications;
mod results;
mod sites;
use crate::{mapped::Problems, raw::Field};
use biodata::{
    Markdown, NctId, StudyType, TrialArm, TrialCard, TrialEligibility, TrialIntervention,
    TrialOutcome, TrialPhase, TrialSex,
};
use biomcp_types::Source;
use posted::Enrollment;

use biomcp_fetch::{BadReply, Freshness, Leg, Reply, ReplyMetadata, RequestError};
use serde::{Deserialize, Serialize};
/// Whole source protocol projection; query owns section paging.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Detail {
    /// Rejected nonidentity fields retained with this snapshot.
    pub problems: Vec<biomcp_types::Problem>,
    /// Whole sites with attached contacts.
    pub locations: Box<[biodata::TrialLocation]>,
    /// Registry-wide central contacts.
    pub contacts: Box<[biodata::TrialContact]>,
    /// Overall officials, separate from contacts.
    pub officials: Box<[biodata::TrialOfficial]>,
    /// Native publication records.
    pub references: Box<[biodata::TrialReference]>,
    /// Validated posted document manifest.
    pub documents: Box<[biodata::TrialDocument]>,
    /// Canonical ClinicalTrials.gov identity for requests and continuations.
    pub nct_id: NctId,
    /// Whole card.
    pub card: TrialCard,
    /// Complete source eligibility module.
    pub eligibility: Option<TrialEligibility>,
    /// All outcomes in native collection and record order.
    pub outcomes: Box<[TrialOutcome]>,
    /// Whole source arm rows.
    pub arms: Box<[TrialArm]>,
    /// Whole source intervention rows.
    pub interventions: Box<[TrialIntervention]>,
    /// Posted native results in source order.
    pub results: Box<[biomcp_types::TrialResultRecord]>,
    /// Results first publicly posted date from the protocol status.
    pub results_first_posted: Option<biodata::PartialDate>,
    /// Registered enrollment count and qualifier from the design module.
    pub enrollment: Option<biomcp_types::TrialEnrollment>,
    /// Registry's reason the study stopped early, from the protocol status.
    pub why_stopped: Option<Box<str>>,
    /// Actual refused native records, including refused document manifest records.
    #[serde(default = "super::refusals::none", with = "super::refusals")]
    pub refusals: crate::Refusal,
    /// Actual refused document manifest records, independent of optional labels.
    #[serde(default = "super::refusals::none", with = "super::refusals")]
    pub document_refusals: crate::Refusal,
}
/// Read a native protocol, resolving an obsolete ID when the registry redirects it.
pub fn get_with_alias(leg: &Leg<'_>, id: NctId) -> Result<(Detail, ReplyMetadata), RequestError> {
    let error = match get(leg, id) {
        Ok(detail) => return Ok(detail),
        Err(error) => error,
    };
    if matches!(error, RequestError::Source(e) if matches!(e.status, Some(301 | 302 | 303 | 307 | 308)))
        && let Some(canonical) = super::alias::resolve(leg, id)?
    {
        return get(leg, canonical);
    }
    Err(error)
}

/// Read one exact native protocol and preserve that reply's timestamp.
pub fn get(leg: &Leg<'_>, id: NctId) -> Result<(Detail, ReplyMetadata), RequestError> {
    let endpoint = super::SPEC
        .get("/studies")
        .fresh(Freshness::Days(1))
        .with_segments(&[biomcp_fetch::PathSegment::new(&id.to_string())?]);
    let (raw, metadata) = leg
        .call(
            &endpoint,
            Input::Params(&[]),
            Read::<Study>::json().check(&|raw| {
                (raw.protocol_section.identification_module.nct_id == id)
                    .then_some(())
                    .ok_or(BadReply)
            }),
        )
        .map(|received| (received.value, received.meta))?;
    Ok((raw.detail(), metadata))
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Study {
    protocol_section: Protocol,
    document_section: Option<Field<publications::Documents>>,
    results_section: Option<Field<results::Results>>,
}
impl Study {
    fn detail(self) -> Detail {
        let id = self.protocol_section.identification_module.nct_id;
        let mut detail = self.protocol_section.detail();
        let mut problems = Problems {
            source: Source::ClinicalTrialsGov,
            record: crate::mapped::record(id),
            list: detail.problems,
        };
        detail.documents = problems
            .field("documentSection", self.document_section)
            .map_or_else(Box::default, |d| {
                d.mapped(id, &mut problems, &mut detail.document_refusals)
            });
        detail.results = problems
            .field("resultsSection", self.results_section)
            .map_or_else(Box::default, |r| {
                r.rows(&mut problems, &mut detail.refusals)
            });
        detail.refusals.include(detail.document_refusals);
        detail.problems = problems.list;
        detail
    }
}
impl Reply for Study {
    fn check(&self) -> Result<(), BadReply> {
        Ok(())
    }
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Protocol {
    references_module: Option<Field<publications::References>>,
    identification_module: Identification,
    status_module: Option<Field<Status>>,
    design_module: Option<Field<Design>>,
    description_module: Option<Field<Description>>,
    conditions_module: Option<Field<Conditions>>,
    sponsor_collaborators_module: Option<Field<Sponsor>>,
    eligibility_module: Option<Field<Eligibility>>,
    outcomes_module: Option<Field<Outcomes>>,
    arms_interventions_module: Option<Field<Arms>>,
    contacts_locations_module: Option<Field<sites::ContactsLocations>>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Identification {
    nct_id: NctId,
    brief_title: Option<Field<Box<str>>>,
    org_study_id_info: Option<Field<identity::SecondaryId>>,
    secondary_id_infos: Option<Field<Vec<Field<identity::SecondaryId>>>>,
}
#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Status {
    overall_status: Option<Field<Box<str>>>,
    why_stopped: Option<Field<Box<str>>>,
    results_first_post_date_struct: Option<Field<RawDate>>,
    last_update_post_date_struct: Option<Field<RawDate>>,
    start_date_struct: Option<Field<RawDate>>,
    primary_completion_date_struct: Option<Field<RawDate>>,
    completion_date_struct: Option<Field<RawDate>>,
}
#[derive(Deserialize)]
pub(in crate::ctgov) struct RawDate {
    date: Option<Field<biodata::PartialDate>>,
    #[serde(rename = "type")]
    kind: Option<Field<biodata::TrialDateKind>>,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Design {
    study_type: Option<Field<StudyType>>,
    phases: Option<Field<Vec<Field<TrialPhase>>>>,
    enrollment_info: Option<Field<Enrollment>>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Description {
    brief_summary: Option<Field<Markdown>>,
}
#[derive(Deserialize)]
struct Conditions {
    conditions: Option<Field<Vec<Field<Box<str>>>>>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Sponsor {
    lead_sponsor: Option<Field<Name>>,
}
#[derive(Deserialize)]
struct Name {
    name: Option<Field<Box<str>>>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Eligibility {
    minimum_age: Option<Field<Box<str>>>,
    maximum_age: Option<Field<Box<str>>>,
    sex: Option<Field<TrialSex>>,
    healthy_volunteers: Option<Field<bool>>,
    eligibility_criteria: Option<Field<Markdown>>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Outcomes {
    primary_outcomes: Option<Field<Vec<Field<Outcome>>>>,
    secondary_outcomes: Option<Field<Vec<Field<Outcome>>>>,
    other_outcomes: Option<Field<Vec<Field<Outcome>>>>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Outcome {
    measure: Option<Field<Box<str>>>,
    description: Option<Field<Markdown>>,
    time_frame: Option<Field<Box<str>>>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Arms {
    arm_groups: Option<Field<Vec<Field<arms::Arm>>>>,
    interventions: Option<Field<Vec<Field<Intervention>>>>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Intervention {
    name: Option<Field<Box<str>>>,
    #[serde(rename = "type")]
    kind: Option<Field<biodata::TrialInterventionKind>>,
    description: Option<Field<Markdown>>,
    arm_group_labels: Option<Field<Vec<Field<Box<str>>>>>,
    other_names: Option<Field<Vec<Field<Box<str>>>>>,
}

#[cfg(test)]
mod dropped_fields {
    use super::Study;
    use crate::dropped_fields_tests::{check, recorded_body};

    #[test]
    fn recorded_ctgov_fields() -> Result<(), Box<dyn std::error::Error>> {
        let body = recorded_body(
            include_str!(
                "../../../../tests/replies/trial/get/NCT04303780/ctgov/2a717e30f4d99aff554b4c5972dbcdfb329fc58a0b620d06354171fb2df9d49b.json"
            ),
            "",
        )?;
        check(
            "ctgov",
            body,
            include_str!("../../tests/dropped-fields/ctgov.txt"),
            |body| {
                let study: Study = serde_json::from_value(body)?;
                serde_json::to_value(study.detail())
            },
        )?;
        Ok(())
    }
}
