//! Projected ClinicalTrials.gov study fields for grouped stage classification.
use super::arms::ArmInput;
use super::interventions::InterventionInput;
use super::pick::TrialMeta;
use biodata::NctId;
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Study {
    protocol_section: Protocol,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Protocol {
    identification_module: Identification,
    status_module: Option<Status>,
    design_module: Option<Design>,
    sponsor_collaborators_module: Option<Sponsor>,
    conditions_module: Option<Conditions>,
    arms_interventions_module: Option<Arms>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Identification {
    nct_id: NctId,
    brief_title: Option<Box<str>>,
    official_title: Option<Box<str>>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Status {
    overall_status: Option<Box<str>>,
}
#[derive(Deserialize)]
struct Design {
    phases: Option<Vec<Box<str>>>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Sponsor {
    lead_sponsor: Option<Organization>,
    collaborators: Option<Vec<Organization>>,
}
#[derive(Deserialize)]
struct Organization {
    name: Option<Box<str>>,
}
#[derive(Deserialize)]
struct Conditions {
    conditions: Option<Vec<Box<str>>>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Arms {
    interventions: Option<Vec<Intervention>>,
    arm_groups: Option<Vec<ArmGroup>>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Intervention {
    #[serde(rename = "type")]
    kind: Option<Box<str>>,
    name: Option<Box<str>>,
    other_names: Option<Vec<Box<str>>>,
    arm_group_labels: Option<Vec<Box<str>>>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ArmGroup {
    #[serde(rename = "type")]
    kind: Option<Box<str>>,
    label: Option<Box<str>>,
    intervention_names: Option<Vec<Box<str>>>,
}

impl super::super::every_page::Study for Study {
    fn id(&self) -> NctId {
        self.protocol_section.identification_module.nct_id
    }
}

pub(super) struct StudyParts {
    pub(super) meta: TrialMeta,
    pub(super) brief_title: Option<Box<str>>,
    pub(super) official_title: Option<Box<str>>,
    pub(super) arm_groups: Vec<ArmGroup>,
    pub(super) interventions: Vec<Intervention>,
}

impl Study {
    pub(super) fn into_parts(self) -> StudyParts {
        let p = self.protocol_section;
        let id = p.identification_module;
        let status = p.status_module.and_then(|s| s.overall_status);
        let phases = p.design_module.and_then(|d| d.phases).unwrap_or_default();
        let (sponsor, collaborators) = p
            .sponsor_collaborators_module
            .map(|s| (s.lead_sponsor, s.collaborators.unwrap_or_default()))
            .unwrap_or_default();
        let sponsor = sponsor.and_then(|lead| lead.name);
        let collaborators = collaborators.into_iter().filter_map(|other| other.name);
        let sponsors = sponsor.iter().cloned().chain(collaborators).collect();
        let conditions = p
            .conditions_module
            .and_then(|c| c.conditions)
            .unwrap_or_default();
        let (interventions, arm_groups) = p
            .arms_interventions_module
            .map(|a| {
                (
                    a.interventions.unwrap_or_default(),
                    a.arm_groups.unwrap_or_default(),
                )
            })
            .unwrap_or_default();
        let meta = TrialMeta {
            sponsors,
            ..TrialMeta::from_raw(id.nct_id, &phases, status, sponsor, conditions)
        };
        StudyParts {
            meta,
            brief_title: id.brief_title,
            official_title: id.official_title,
            arm_groups,
            interventions,
        }
    }
}

pub(super) fn arm_inputs(groups: &[ArmGroup]) -> Vec<ArmInput<'_>> {
    groups
        .iter()
        .map(|a| ArmInput {
            kind: a.kind.as_deref(),
            label: a.label.as_deref(),
            intervention_names: a.intervention_names.as_deref().unwrap_or(&[]),
        })
        .collect()
}

pub(super) fn intr_inputs(items: &[Intervention]) -> Vec<InterventionInput<'_>> {
    items
        .iter()
        .map(|i| {
            InterventionInput::new(
                i.kind.as_deref(),
                i.name.as_deref(),
                i.other_names.as_deref().unwrap_or(&[]),
                i.arm_group_labels.as_deref().unwrap_or(&[]),
            )
        })
        .collect()
}

const MAX_TERMS_PER_GROUP: usize = 60;
const MAX_QUERY_CHARS: usize = 1800;

/// What the registry is asked for one drug: its names, or all parts of a combination.
pub(super) struct AskedNames {
    /// The caller's names, then NCI's.
    pub(super) names: Vec<Box<str>>,
    pub(super) by_caller: usize,
    /// Those of NCI's names that are codes.
    pub(super) codes: Vec<Box<str>>,
    pub(super) parts: Vec<Box<str>>,
}

impl AskedNames {
    fn quoted(&self) -> Vec<String> {
        let mut terms: Vec<_> = self.names.iter().map(|name| quote(name)).collect();
        if !self.parts.is_empty() {
            let parts: Vec<_> = self.parts.iter().map(|part| quote(part)).collect();
            terms.push(format!("({})", parts.join(" AND ")));
        }
        terms
    }
}

pub(super) fn pack_groups(drugs: &[AskedNames]) -> Vec<Vec<usize>> {
    let mut groups: Vec<Vec<usize>> = Vec::new();
    let (mut terms, mut chars) = (0, 0);
    for (idx, drug) in drugs.iter().enumerate() {
        let quoted = drug.quoted();
        let length: usize = quoted.iter().map(|term| term.len() + " OR ".len()).sum();
        terms += quoted.len();
        chars += length;
        match groups.last_mut() {
            Some(group) if terms <= MAX_TERMS_PER_GROUP && chars <= MAX_QUERY_CHARS => {
                group.push(idx);
            }
            _ => {
                groups.push(vec![idx]);
                (terms, chars) = (quoted.len(), length);
            }
        }
    }
    groups
}

/// The search for a group of drugs.
pub(super) fn group_expr(drugs: &[AskedNames], group: &[usize]) -> String {
    let asked = group.iter().filter_map(|&idx| drugs.get(idx));
    let mut terms: Vec<_> = asked.flat_map(AskedNames::quoted).collect();
    let mut seen = std::collections::BTreeSet::new();
    terms.retain(|term| seen.insert(term.to_lowercase()));
    terms.join(" OR ")
}

/// The search for one drug by the caller's names alone.
pub(super) fn caller_expr(drug: &AskedNames) -> String {
    let names = drug.names.iter().take(drug.by_caller);
    names
        .map(|name| quote(name))
        .collect::<Vec<_>>()
        .join(" OR ")
}

fn quote(term: &str) -> String {
    format!("\"{}\"", term.replace('\\', "\\\\").replace('"', "\\\""))
}
