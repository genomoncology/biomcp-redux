//! Confirm the name and role on a single drug entry before counting a report.
use super::raw;
use crate::adverse_event_sources::received;
use biodata::PartialDate;
use biomcp_fetch::{BadReply, Leg, RequestError};
use biomcp_types::{AdverseEventSearch, FAERS_SUSPECT_CODE, openfda_words};

pub(super) const CANDIDATE_LIMIT: u32 = biomcp_types::SEARCH_PAGE_MAX;

/// The publisher matched more reports than can be checked for the suspect role.
#[derive(Debug)]
pub struct CandidateCap {
    /// Publisher candidate total before checking the role on each drug entry.
    pub total: u64,
    /// A receipt day whose candidate count fits, if one could be verified.
    pub day: Result<Option<PartialDate>, RequestError>,
}

impl CandidateCap {
    /// Explain why the candidate count cannot answer the requested search.
    pub fn guidance(&self) -> String {
        format!(
            "FAERS returned {} candidates. This suspect-role search is too broad because \
             BioMCP can check at most {CANDIDATE_LIMIT} candidate reports.",
            self.total
        )
    }
}

pub(super) fn filter(
    leg: &Leg<'_>,
    query: &AdverseEventSearch,
    selector: &str,
    value: raw::Response<raw::Candidate>,
) -> Result<raw::Response, CandidateCap> {
    let (mut meta, results) = match value {
        raw::Response::Page { meta, results } => (meta, results),
        raw::Response::Absent { error } => return Ok(raw::Response::Absent { error }),
    };
    let limit = u64::from(CANDIDATE_LIMIT);
    if meta.results.total > limit {
        let day = if query.received_from().is_some() && query.received_from() == query.received_to()
        {
            Ok(None)
        } else {
            match first_complete_day(&results) {
                Ok(Some(day)) => Ok(Some(day)),
                _ => received::latest_fitting_faers_day(leg, selector, limit),
            }
        };
        return Err(CandidateCap {
            total: meta.results.total,
            day,
        });
    }
    let matches = matching(query, results);
    meta.results.total = matches.len() as u64;
    let results = matches
        .into_iter()
        .skip(query.offset() as usize)
        .take(query.limit() as usize)
        .collect();
    Ok(raw::Response::Page { meta, results })
}

// The candidates are sorted newest first. If the last row is from an older day,
// the first day's whole candidate set is already here.
fn first_complete_day(results: &[raw::Candidate]) -> Result<Option<PartialDate>, BadReply> {
    let day = |row: Option<&raw::Candidate>| {
        row.and_then(|row| row.header.receivedate.as_ref()?.as_ref())
            .map(|date| received::day_of(date))
            .transpose()
    };
    Ok(day(results.first())?
        .zip(day(results.last())?)
        .filter(|(first, last)| first.to_string() > last.to_string())
        .map(|(first, _)| first))
}

fn matching(query: &AdverseEventSearch, reports: Vec<raw::Candidate>) -> Vec<raw::Header> {
    let names: Vec<_> = query
        .text()
        .into_iter()
        .chain(query.drug())
        .map(|name| openfda_words(name.as_str()))
        .collect();
    reports
        .into_iter()
        .filter_map(|report| {
            report
                .patient
                .drug
                .iter()
                .any(|drug| {
                    drug.drugcharacterization.as_deref() == Some(FAERS_SUSPECT_CODE)
                        && names.iter().any(|name| has_name(drug, name))
                })
                .then_some(report.header)
        })
        .collect()
}

fn has_name(drug: &raw::Drug, name: &str) -> bool {
    drug.medicinalproduct
        .as_deref()
        .into_iter()
        .chain(drug.openfda.iter().flat_map(|names| {
            names
                .generic_name
                .iter()
                .chain(&names.brand_name)
                .flatten()
                .map(AsRef::as_ref)
        }))
        .any(|value| value.trim().eq_ignore_ascii_case(name))
}
