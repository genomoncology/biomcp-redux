//! Grouped ClinicalTrials.gov stage lookup for up to 20 drugs, streamed page by page.
mod arms;
mod codes;
mod interventions;
mod matcher;
mod names;
mod note;
mod pick;
mod rank;
mod split;
mod wire;

use crate::ncit::{DrugName, joined_name};
use biodata::Text;
use biomcp_fetch::{Leg, LegReport, RequestError};
use biomcp_types::{Reason, ResolvedSearch, TrialDrugStage, TrialSearch};
use matcher::DrugMatcher;
use rank::DrugAcc;
use std::collections::BTreeMap;
use wire::{AskedNames, Study, arm_inputs, caller_expr, group_expr, intr_inputs, pack_groups};

const FIELDS: &str = "NCTId,BriefTitle,OfficialTitle,OverallStatus,Phase,Condition,\
    LeadSponsorName,CollaboratorName,InterventionType,InterventionName,InterventionOtherName,\
    InterventionArmGroupLabel,ArmGroupLabel,ArmGroupType,ArmGroupInterventionName";
const PAGE_SIZE: &str = "1000";

/// One asked drug: the caller's names, the one it is asked by first, and what NCI adds.
#[derive(Debug, Clone)]
pub struct DrugInput {
    /// The caller's names; the first one names the row.
    pub names: Vec<Box<str>>,
    /// NCI's names, or why there are none.
    pub nci: NciNames,
    /// Salts and esters that only one source links to the drug. Their trials are counted apart.
    pub apart: Vec<Box<str>>,
    /// Each part of a combination, with its drug's other names.
    pub parts: Vec<(Box<str>, Vec<String>)>,
}

/// The parts of the first name that is a combination's.
pub fn combined_parts(names: &[Box<str>]) -> Vec<Box<str>> {
    let mut written = names.iter().map(|name| split::written_parts(name));
    written.find(|parts| !parts.is_empty()).unwrap_or_default()
}

/// What the NCI Thesaurus says about an asked drug's names.
#[derive(Debug, Clone)]
pub enum NciNames {
    /// The caller wants only the names given.
    NotAsked,
    /// NCI could not be read.
    Unread,
    /// NCI has no single concept for the name.
    NoEntry,
    /// The names of the drug's concept.
    Found(Vec<DrugName>),
}

/// One grouped ClinicalTrials.gov request that did not finish every page.
#[derive(Debug, Clone)]
pub struct UnreadGroup {
    /// Caller drug indices belonging to this unfinished group.
    pub drug_indices: Vec<usize>,
    /// Registry total matched trials for this group, or 0 if the first page failed.
    pub matched: u64,
    /// Trials read before the group stopped.
    pub read: u64,
    /// Whether this group stopped because the deadline ran out.
    pub timed_out: bool,
}

/// Streamed stage rows across all grouped registry requests, plus any unread failure.
#[derive(Debug)]
pub struct DrugStages {
    /// One stage row per asked drug, in caller order.
    pub rows: Vec<TrialDrugStage>,
    /// Registry total of matched trials across the grouped searches.
    pub matched: u64,
    /// Number of trial records read across the returned registry pages.
    pub read: u64,
    /// Caller drug names touched by a registry page that could not be read.
    pub unread_drugs: Vec<Box<str>>,
    /// Unfinished registry groups with their known counts, for split `next` calls.
    pub unread_groups: Vec<UnreadGroup>,
    /// First registry failure on an unread group or page, if any.
    pub unread: Option<RequestError>,
    /// Reports for the NCI ancestry checks made while reading registry pages.
    pub radiation_checks: Vec<(LegReport, Option<RequestError>)>,
}

/// Ask ClinicalTrials.gov in grouped searches and stream every page into per-drug accumulators.
pub fn drug_stages(
    leg: &Leg<'_>,
    query: &ResolvedSearch<TrialSearch>,
    gene: Option<&str>,
    conditions: &[Text],
    inputs: &[DrugInput],
) -> Result<DrugStages, RequestError> {
    let (mut accs, drugs): (Vec<_>, Vec<_>) = inputs.iter().map(prepared).unzip();
    let mut base =
        super::search_query::resolved_parameters(query, gene, conditions, query.id().copied());
    base.insert("fields".into(), FIELDS.into());
    base.insert("pageSize".into(), PAGE_SIZE.into());
    base.insert("countTotal".into(), "true".into());

    let mut state = RunState::default();
    for group in pack_groups(&drugs) {
        run_group(leg, &base, &drugs, &group, &mut accs, &mut state);
    }

    if !state.any_ok {
        return Err(state.first_error.unwrap_or_else(|| {
            biomcp_fetch::bad_reply(biomcp_types::Source::ClinicalTrialsGov, None)
        }));
    }
    let unread_drugs = accs
        .iter()
        .filter(|a| a.unread)
        .map(|a| a.name.clone())
        .collect();
    let radiation_checks = accs
        .iter_mut()
        .filter_map(|a| a.radiation_check.take())
        .collect();
    Ok(DrugStages {
        radiation_checks,
        rows: accs.into_iter().map(DrugAcc::into_row).collect(),
        matched: state.matched,
        read: state.read,
        unread_drugs,
        unread_groups: state.unread_groups,
        unread: state.first_error,
    })
}

fn prepared(input: &DrugInput) -> (DrugAcc, AskedNames) {
    let mut names = input.names.clone();
    let mut codes = Vec::new();
    let mut radiation_name = None;
    if let NciNames::Found(entries) = &input.nci {
        // One name that the registry can't search would fail the whole request. It reads a
        // caller's TDXd as another word than NCI's T-DXd, so both spellings stay.
        for found in entries.iter().filter(|found| super::name_fits(&found.name)) {
            if found.radiation_only {
                radiation_name = Some(joined_name(&found.name));
            } else if !names
                .iter()
                .any(|own| own.eq_ignore_ascii_case(&found.name))
            {
                names.push(found.name.clone());
                codes.extend(found.code.then(|| found.name.clone()));
            }
        }
    }
    let mut matcher = DrugMatcher::new(&names.iter().map(AsRef::as_ref).collect::<Vec<_>>());
    matcher.radiation_name = radiation_name;
    matcher.add_part_names(&input.parts);
    let terms = AskedNames {
        by_caller: input.names.len(),
        codes,
        parts: matcher.parts.clone(),
        names,
    };
    (DrugAcc::new(&terms, input, matcher), terms)
}

#[derive(Default)]
struct RunState {
    matched: u64,
    read: u64,
    any_ok: bool,
    unread_groups: Vec<UnreadGroup>,
    first_error: Option<RequestError>,
}

fn run_group(
    leg: &Leg<'_>,
    base: &BTreeMap<String, String>,
    drugs: &[AskedNames],
    group: &[usize],
    accs: &mut [DrugAcc],
    state: &mut RunState,
) {
    let mut params = base.clone();
    params.insert("query.intr".into(), group_expr(drugs, group));
    match stream_into(leg, params, group, accs) {
        Ok(res) => finish_group(group, accs, state, res),
        Err(err) if rejected(err) => match group {
            &[only] => {
                let expr = drugs.get(only).map(caller_expr).unwrap_or_default();
                let mut params = base.clone();
                params.insert("query.intr".into(), expr);
                match stream_into(leg, params, group, accs) {
                    Ok(res) => finish_group(group, accs, state, res),
                    Err(err) => mark_unread(group, accs, (0, 0, err), state),
                }
            }
            _ => {
                let (left, right) = group.split_at(group.len() / 2);
                run_group(leg, base, drugs, left, accs, state);
                run_group(leg, base, drugs, right, accs, state);
            }
        },
        Err(err) => mark_unread(group, accs, (0, 0, err), state),
    }
}

fn finish_group(
    group: &[usize],
    accs: &mut [DrugAcc],
    state: &mut RunState,
    (matched, read, unread): (u64, u64, Option<RequestError>),
) {
    state.any_ok = true;
    state.matched += matched;
    state.read += read;
    for &idx in group {
        if let Some(acc) = accs.get_mut(idx) {
            acc.group_matched += matched;
        }
    }
    if let Some(err) = unread {
        mark_unread(group, accs, (matched, read, err), state);
    }
}

fn mark_unread(
    group: &[usize],
    accs: &mut [DrugAcc],
    (matched, read, err): (u64, u64, RequestError),
    state: &mut RunState,
) {
    for &idx in group {
        if let Some(acc) = accs.get_mut(idx) {
            acc.unread = true;
        }
    }
    state.unread_groups.push(UnreadGroup {
        drug_indices: group.to_vec(),
        matched,
        read,
        timed_out: is_timeout(err),
    });
    if state.first_error.is_none() {
        state.first_error = Some(err);
    }
}

/// Stream every page of one grouped request straight into the affected drug accumulators.
fn stream_into(
    leg: &Leg<'_>,
    params: BTreeMap<String, String>,
    group: &[usize],
    accs: &mut [DrugAcc],
) -> Result<(u64, u64, Option<RequestError>), RequestError> {
    let pages = super::every_page::read_pages::<Study, ()>(leg, params, |_, study| {
        let parts = study.into_parts();
        let arm_in = arm_inputs(&parts.arm_groups);
        let intr_in = intr_inputs(&parts.interventions);
        let text_tokens: Vec<Vec<String>> = [
            parts.brief_title.as_deref(),
            parts.official_title.as_deref(),
        ]
        .into_iter()
        .chain(arm_in.iter().map(|a| a.label))
        .flatten()
        .map(split::word_tokens)
        .filter(|t| !t.is_empty())
        .collect();

        for &idx in group {
            let Some(acc) = accs.get_mut(idx) else {
                continue;
            };
            acc.check_radiation(leg, &intr_in);
            acc.count_apart(&parts.meta, &intr_in);
            if let Some(role) = arms::classify(&text_tokens, &arm_in, &intr_in, &acc.matcher) {
                acc.record(&parts.meta, role, &text_tokens, &intr_in);
            }
        }
    })?;
    Ok((pages.matched, pages.read, pages.unread))
}

fn rejected(err: RequestError) -> bool {
    matches!(err, RequestError::Source(e) if matches!(e.status, Some(400 | 413 | 414)))
}

fn is_timeout(err: RequestError) -> bool {
    matches!(err, RequestError::Source(e) if e.reason == Reason::DeadlineExceeded)
}
