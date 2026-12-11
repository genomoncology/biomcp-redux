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
    /// The newest receipt-date window whose whole candidate set fits, if one could be verified.
    pub window: Result<Option<ReceiptWindow>, RequestError>,
}

/// Consecutive receipt dates, newest first from the search's latest report, whose candidates
/// all fit the role check.
#[derive(Clone, Copy, Debug)]
pub struct ReceiptWindow {
    /// First receipt day of the window.
    pub from: PartialDate,
    /// Last receipt day of the window.
    pub to: PartialDate,
    /// Publisher candidates received in the window, before the role check.
    pub count: u64,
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
        let window = if query.received_from().is_some() && query.received_from() == query.received_to()
        {
            Ok(None)
        } else {
            match complete_days(&results) {
                Ok(days) if !days.is_empty() => Ok(newest_window(days, limit)),
                _ => received::faers_day_counts(leg, selector)
                    .map(|days| newest_window(days, limit)),
            }
        };
        return Err(CandidateCap {
            total: meta.results.total,
            window,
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

// The candidates are sorted newest first, and the page holds fewer rows than the total, so the
// oldest day on the page may be cut short. Every newer day's whole candidate set is here.
fn complete_days(results: &[raw::Candidate]) -> Result<Vec<(PartialDate, u64)>, BadReply> {
    let mut days: Vec<(PartialDate, u64)> = Vec::new();
    for row in results {
        let Some(date) = row.header.receivedate.as_ref().and_then(|date| date.as_ref()) else {
            return Err(BadReply);
        };
        let day = received::day_of(date)?;
        match days.last_mut() {
            Some((last, count)) if *last == day => *count += 1,
            _ => days.push((day, 1)),
        }
    }
    days.pop();
    Ok(days)
}

/// The newest run of receipt days, from newest to oldest, whose candidate total fits the limit.
/// Days that alone exceed the limit are skipped until the run starts.
fn newest_window(mut days: Vec<(PartialDate, u64)>, limit: u64) -> Option<ReceiptWindow> {
    days.sort_by_key(|(day, _)| std::cmp::Reverse(day.to_string()));
    let mut window: Option<ReceiptWindow> = None;
    for (day, count) in days {
        match &mut window {
            None if (1..=limit).contains(&count) => {
                window = Some(ReceiptWindow {
                    from: day,
                    to: day,
                    count,
                });
            }
            None => {}
            Some(open) if open.count.saturating_add(count) <= limit => {
                open.from = day;
                open.count += count;
            }
            Some(_) => break,
        }
    }
    window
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
