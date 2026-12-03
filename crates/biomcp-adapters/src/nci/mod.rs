//! Explicit keyed NCI Clinical Trials Search access, without vocabulary translation.
use biomcp_fetch::{Input, Read};
pub mod biomarker;
mod biomarker_map;
mod biomarker_raw;
mod eligibility;
pub mod organization;
mod organization_map;
mod organization_raw;
mod parameters;
pub use parameters::parameters;
mod sites;
mod trial_biomarker;
mod trial_map;
mod trial_protocol;
mod trial_raw;
use biodata::{NctId, Text};

use biomcp_fetch::{
    Arg, BadReply, Credential, Endpoint, Freshness, KeyPlace, KeyUse, Leg, Reply, RequestError,
    SecretName, SourceSpec,
};
use biomcp_types::{NciDisease, NciTrial};
use serde::{Deserialize, Serialize};
use std::time::Duration;
/// NCI requires the user's own API key for every request, including health probes.
pub static SPEC: SourceSpec = SourceSpec {
    destinations: biomcp_fetch::Destinations::Primary,
    user_agent: None,
    source: biomcp_types::Source::Nci,
    base: "https://clinicaltrialsapi.cancer.gov/api/v2",
    key: KeyUse::Required(Credential {
        tier: biomcp_types::KeyTier::Fallback,
        secret: SecretName::NciApiKey,
        place: KeyPlace::Header("X-API-KEY"),
    }),
    quota: &crate::quotas::NCI,
    deadline: Duration::from_secs(15),
    command_budget: None,
    terms: biomcp_fetch::Terms {
        name: "NCI Clinical Trials Search publisher terms; user's API key required",
        url: "https://www.cancer.gov/syndication/api",
        usage: biomcp_types::Use::Open,
    },
};
/// Native trial search, also used for one bounded health request.
pub const PAGE_LIMIT: u32 = 50;
/// Compact card sample; the diseases section returns every original concept.
pub const CARD_DISEASES: usize = 3;
/// Card summary preview; complete text remains in the summary section.
pub const CARD_SUMMARY_CHARACTERS: usize = 500;
/// Native endpoint with shared transport policy.
pub const SEARCH: Endpoint = SPEC.get("/trials").fresh(Freshness::Days(1));
const DETAIL: Endpoint = SPEC.get("/trials").fresh(Freshness::Days(1));
/// Native page, preserving provider counts and order.
#[derive(Debug, Deserialize)]
#[serde(from = "trial_map::Page")]
pub struct Page {
    /// Actual refused native records in this collection.
    pub refusals: crate::Refusal,
    /// Native trial rows received before refused identities are filtered.
    pub received: u32,
    /// Publisher total, never a local count.
    pub total: u64,
    /// Checked publisher trial rows.
    pub data: Vec<Trial>,
    /// One identity problem when the page refused a trial row.
    pub problems: Vec<biomcp_types::Problem>,
}
impl Reply for Page {
    fn check(&self) -> Result<(), BadReply> {
        if self.received > PAGE_LIMIT || u64::from(self.received) > self.total {
            return Err(BadReply);
        }
        Ok(())
    }
}
/// Source-native identity and card fields. Extra source fields remain adapter-owned.
#[derive(Debug, Deserialize)]
#[serde(from = "trial_raw::Trial")]
pub struct Trial {
    /// Actual refused native child records.
    pub refusals: crate::Refusal,
    /// Shared protocol indexed by NCI identity.
    pub protocol: biodata::TrialCard,
    nct_id: NctId,
    phase: Option<biomcp_types::NciTrialPhase>,
    brief_summary: Option<Box<str>>,
    diseases: Vec<NciDisease>,
    biomarkers: Option<crate::raw::Field<Vec<crate::raw::Field<trial_biomarker::Biomarker>>>>,
    sites: Option<crate::raw::Field<Vec<crate::raw::Field<sites::Site>>>>,
    eligibility: Option<biomcp_types::NciEligibility>,
    arms: Box<[biomcp_types::NciArmRecord]>,
    outcome_measures: Box<[biomcp_types::NciOutcome]>,
    problems: Vec<biomcp_types::Problem>,
}
/// Native sections and compact card from one validated source record.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Detail {
    /// Actual refused native child records persisted with the snapshot.
    #[serde(
        default = "crate::mapped::refusal_serde::none",
        with = "crate::mapped::refusal_serde"
    )]
    pub refusals: crate::Refusal,
    /// Rejected optional source fields.
    pub problems: Vec<biomcp_types::Problem>,
    /// Compact source-native card.
    pub card: NciTrial,
    /// Shared protocol, including the registry cross-reference.
    pub protocol: biodata::TrialCard,
    /// Complete source summary, without trimming or rewriting.
    pub summary: Option<Box<str>>,
    /// Original disease concepts, without deduplication or inferred ranking.
    pub diseases: Box<[NciDisease]>,
    /// Original criteria and native structured fields.
    pub eligibility: Option<biomcp_types::NciEligibility>,
    /// Original outcomes in source order.
    pub outcomes: Box<[biomcp_types::NciOutcome]>,
    /// Original arm and intervention records with preserved relationships.
    pub arms: Box<[biomcp_types::NciArmRecord]>,
}
impl Reply for Trial {
    fn check(&self) -> Result<(), BadReply> {
        if !self.protocol.id.id.as_str().starts_with("NCI-") {
            return Err(BadReply);
        }
        Ok(())
    }
}
impl Trial {
    /// Rejected native fields from this record.
    pub fn problems(&self) -> &[biomcp_types::Problem] {
        &self.problems
    }
    /// Native publisher card, with no clinical interpretation or inferred fields.
    pub fn card(&self, summary: bool) -> NciTrial {
        NciTrial {
            nci_id: self.protocol.id.id.clone(),
            nct_id: self.nct_id,
            brief_title: self
                .protocol
                .title
                .as_deref()
                .and_then(|text| Text::new(text).ok()),
            current_trial_status: self
                .protocol
                .status
                .as_deref()
                .and_then(|text| Text::new(text).ok()),
            phase: self.phase.clone(),
            matched_biomarkers: Box::default(),
            matched_site: None,
            matching_sites: None,
            brief_summary: if summary {
                self.brief_summary
                    .as_ref()
                    .map(|s| biomcp_types::NciTextPage {
                        continuation: None,
                        text: s.chars().take(CARD_SUMMARY_CHARACTERS).collect(),
                        offset: 0,
                        total_characters: s.chars().count() as u32,
                    })
            } else {
                None
            },
            diseases: biomcp_types::TrialRecords::new(
                0,
                self.diseases.len() as u32,
                self.diseases
                    .iter()
                    .take(CARD_DISEASES)
                    .map(|d| biomcp_types::NciDiseaseRef {
                        name: d.name.clone(),
                        nci_thesaurus_concept_id: d.nci_thesaurus_concept_id.clone(),
                    })
                    .collect(),
            ),
        }
    }
    fn detail(self) -> Detail {
        let card = self.card(true);
        Detail {
            refusals: self.refusals,
            problems: self.problems,
            card,
            protocol: self.protocol,
            summary: self.brief_summary,
            diseases: self.diseases.into(),
            eligibility: self.eligibility,
            outcomes: self.outcome_measures,
            arms: self.arms,
        }
    }
}
/// Retrieve and check one source-native search page before cache admission.
pub fn search(leg: &Leg<'_>, params: &[(String, String)]) -> Result<Page, RequestError> {
    let args: Vec<_> = params
        .iter()
        .map(|(k, v)| (k.as_str(), Arg::Text(v)))
        .collect();
    let limit = params
        .iter()
        .find_map(|(name, value)| {
            (name == "size")
                .then(|| value.parse::<usize>().ok())
                .flatten()
        })
        .unwrap_or(PAGE_LIMIT as usize);
    leg.call(
        &SEARCH,
        Input::Params(&args),
        Read::<Page>::json().check(&|page| {
            if page.received as usize <= limit {
                Ok(())
            } else {
                Err(BadReply)
            }
        }),
    )
    .map(|received| (received.value, received.meta))
    .map(|(page, _)| page)
}
/// Exact identity check runs before cache admission and on replay or cache hits.
pub fn get(
    leg: &Leg<'_>,
    id: NctId,
) -> Result<(Detail, biomcp_fetch::ReplyMetadata), RequestError> {
    let endpoint = DETAIL.clone().with_path(format!("/trials/{id}"))?;
    let (raw, metadata) = leg
        .call(
            &endpoint,
            Input::Params(&[]),
            Read::<Trial>::json().check(&|r| {
                if r.nct_id == id {
                    Ok(())
                } else {
                    Err(BadReply)
                }
            }),
        )
        .map(|received| (received.value, received.meta))?;
    Ok((raw.detail(), metadata))
}

/// Complete source policy and command declaration.
pub(crate) mod decl;

#[cfg(test)]
mod dropped_fields {
    use super::Trial;
    use crate::dropped_fields_tests::{check, recorded_body};

    #[test]
    fn recorded_nci_fields() -> Result<(), Box<dyn std::error::Error>> {
        let body = recorded_body(
            include_str!(
                "../../../../tests/replies/nci/adapter-values/nci/0ff7f0680eaac3c3449fdeaf1991cb1d45fc79a573dd082b98072969924be141.json"
            ),
            "",
        )?;
        check(
            "nci",
            body,
            include_str!("../../tests/dropped-fields/nci.txt"),
            |body| {
                let trial: Trial = serde_json::from_value(body)?;
                // These typed rows are retained outside the exact-detail projection.
                let search = format!("{:?}", (&trial.sites, &trial.biomarkers));
                serde_json::to_value((trial.detail(), search))
            },
        )?;
        Ok(())
    }
}
