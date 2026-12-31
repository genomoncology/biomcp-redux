//! The drugs of every matched trial, each name once, exactly as the registry writes it.
pub(super) mod arm;

use super::drug_words::{Named, Read, Targets};
use arm::ArmGroup;
use biodata::{NctId, Text, TrialIntervention};
use biomcp_fetch::{Leg, RequestError};
use biomcp_types::{ResolvedSearch, SourceNotice, TrialDrug, TrialSearch};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet, btree_map::Entry};

const FIELDS: &str = "NCTId,BriefTitle,OfficialTitle,BriefSummary,InterventionType,\
    InterventionName,InterventionOtherName,InterventionDescription,ArmGroupType,\
    ArmGroupInterventionName";
/// The registry's intervention types that hold drugs. A cell or gene therapy is often GENETIC.
pub(super) const DRUG_TYPES: [&str; 5] = [
    "DRUG",
    "BIOLOGICAL",
    "GENETIC",
    "COMBINATION_PRODUCT",
    "DIETARY_SUPPLEMENT",
];
/// Other names a row shows; a cooperative group can register more than thirty for one drug.
const OTHER_NAMES: usize = 5;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Study {
    protocol_section: Protocol,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Protocol {
    identification_module: Identification,
    description_module: Option<Description>,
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
struct Description {
    brief_summary: Option<Box<str>>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Arms {
    interventions: Option<Vec<Intervention>>,
    arm_groups: Option<Vec<ArmGroup>>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Intervention {
    #[serde(rename = "type")]
    kind: Option<Box<str>>,
    name: Option<Box<str>>,
    description: Option<Box<str>>,
    other_names: Option<Vec<Box<str>>>,
}
impl super::every_page::Study for Study {
    fn id(&self) -> NctId {
        self.protocol_section.identification_module.nct_id
    }
}

/// The drugs of the trials read, and why a later page of the match was not.
#[derive(Debug)]
pub struct Drugs {
    /// Every drug: those that a trial's own words tie to a target first, then those whose own
    /// name does, then by number of trials.
    pub rows: Vec<TrialDrug>,
    /// The registry's total for the search.
    pub matched: u64,
    /// The trials read.
    pub read: u64,
    /// Names registered only as something other than a drug, such as a procedure.
    pub not_drugs: u64,
    /// Drugs with more other names than a row shows.
    pub shortened: u64,
    /// The failure of a page after the first, never a refusal of the search itself.
    pub unread: Option<RequestError>,
}

/// One drug across the trials read, with the statement of the trial that says most about it.
struct Drug {
    trials: u64,
    /// Whether a trial gives it outside a comparator arm.
    studied: bool,
    best: Statement,
}
struct Statement {
    /// Where the words come from, best first; the last place is a trial without any.
    rank: (usize, bool),
    trial: NctId,
    name: Box<str>,
    other_names: Vec<Box<str>>,
    more_names: bool,
    words: Option<Box<str>>,
}
#[derive(Default)]
struct Found {
    drugs: BTreeMap<String, Drug>,
    others: BTreeSet<String>,
}

/// List the drugs of every matched trial.
pub fn drugs(
    leg: &Leg<'_>,
    query: &ResolvedSearch<TrialSearch>,
    gene: Option<&str>,
    conditions: &[Text],
) -> (Result<Drugs, RequestError>, Vec<SourceNotice>) {
    let targets = Targets::new(query.intervention().iter().map(Text::as_str));
    let fields = (gene, conditions, FIELDS);
    let (result, notices) =
        super::every_page::gather(leg, query, fields, |found: &mut Found, study: Study| {
            found.add(study, &targets);
        });
    (result.map(|pages| listed(pages, &targets)), notices)
}

fn listed(pages: super::every_page::Pages<Found>, targets: &Targets) -> Drugs {
    let Found { drugs, mut others } = pages.found;
    // A name that is a test or a procedure in another trial is not placed by its name.
    let by_name: BTreeSet<Box<str>> = drugs
        .iter()
        .filter(|(key, drug)| {
            drug.studied
                && !others.contains(*key)
                && Read::new(&drug.best.name, targets).names_drug_against()
        })
        .map(|(_, drug)| drug.best.name.clone())
        .collect();
    others.retain(|name| !drugs.contains_key(name));
    let shortened = drugs.values().filter(|drug| drug.best.more_names).count() as u64;
    let mut rows: Vec<_> = drugs
        .into_values()
        .map(|Drug { trials, best, .. }| TrialDrug {
            drug: {
                let mut record = TrialIntervention::default();
                record.name = Some(best.name);
                record.other_names = best.other_names.into();

                record
            },
            words: best.words,
            trials,
            url: format!("https://clinicaltrials.gov/study/{}", best.trial).into(),
        })
        .collect();
    // The map already sorts by name; a stable sort keeps that within a number of trials.
    rows.sort_by_cached_key(|row| {
        let name = row.drug.name.as_deref().unwrap_or_default();
        let place = if row.words.is_some() {
            0
        } else if by_name.contains(name) {
            1
        } else {
            2
        };
        (place, std::cmp::Reverse(row.trials))
    });
    Drugs {
        rows,
        matched: pages.matched,
        read: pages.read,
        not_drugs: others.len() as u64,
        shortened,
        unread: pages.unread,
    }
}

/// Spellings that differ only in case, hyphen or space are one name.
fn key(name: &str) -> String {
    name.chars()
        .filter(|c| !c.is_whitespace() && !matches!(c, '-' | '\u{2010}'..='\u{2015}'))
        .flat_map(char::to_lowercase)
        .collect()
}

impl Found {
    fn add(&mut self, study: Study, targets: &Targets) {
        let trial = super::every_page::Study::id(&study);
        let Protocol {
            identification_module: identity,
            description_module,
            arms_interventions_module,
        } = study.protocol_section;
        let (interventions, arms) = arms_interventions_module
            .map(|arms| (arms.interventions, arms.arm_groups))
            .unwrap_or_default();
        let (interventions, arms) = (interventions.unwrap_or_default(), arms.unwrap_or_default());
        let summary = description_module.and_then(|module| module.brief_summary);
        let prose = [identity.brief_title, identity.official_title, summary];
        let prose = prose
            .each_ref()
            .map(|text| Read::new(text.as_deref().unwrap_or_default(), targets));
        let names: Vec<_> = interventions
            .iter()
            .map(|row| row.name.as_deref().unwrap_or_default().trim())
            .collect();
        let mut counted = BTreeSet::new();
        for (row, name) in interventions.iter().zip(&names) {
            let key = key(name);
            if key.is_empty() {
                continue;
            }
            if !row.kind.as_deref().is_some_and(|kind| DRUG_TYPES.contains(&kind)) {
                self.others.insert(key);
                continue;
            }
            let partners: Vec<_> = names.iter().copied().filter(|other| self::key(other) != key).collect();
            let statement = row.statement(trial, name, &partners, &prose, targets);
            let first = counted.insert(key.clone());
            let studied = arm::studied(&arms, &key);
            match self.drugs.entry(key) {
                Entry::Vacant(entry) => {
                    entry.insert(Drug {
                        trials: 1,
                        studied,
                        best: statement,
                    });
                }
                Entry::Occupied(mut entry) => {
                    let drug = entry.get_mut();
                    drug.trials += u64::from(first);
                    drug.studied |= studied;
                    if statement.rank < drug.best.rank {
                        drug.best = statement;
                    }
                }
            }
        }
    }
}

impl Intervention {
    /// What this trial says of the drug: the words of its description, then of the titles and
    /// the summary, then of the names themselves.
    fn statement(
        &self,
        trial: NctId,
        name: &str,
        partners: &[&str],
        prose: &[Read<'_>; 3],
        targets: &Targets,
    ) -> Statement {
        let own = key(name);
        let mut seen = BTreeSet::from([own]);
        let mut other_names: Vec<&str> = self
            .other_names
            .iter()
            .flatten()
            .map(|other| other.trim())
            .filter(|other| !other.is_empty() && seen.insert(key(other)))
            .collect();
        // The registry's own "KRAS G12C" or "ACE inhibitor" there is no name of this drug.
        other_names.retain(|other| !targets.target_or_class(other));
        let named = Named {
            name,
            partners,
        };
        let description = self.description.as_deref().unwrap_or_default();
        let words = named
            .words(description, prose, targets)
            .map(|(rank, words)| (rank, Box::<str>::from(words)));
        let more_names = other_names.len() > OTHER_NAMES;
        other_names.truncate(OTHER_NAMES);
        Statement {
            rank: (
                words.as_ref().map_or(usize::MAX, |(rank, _)| *rank),
                other_names.is_empty(),
            ),
            trial,
            name: name.into(),
            more_names,
            words: words.map(|(_, words)| words),
            other_names: other_names.into_iter().map(Into::into).collect(),
        }
    }
}
