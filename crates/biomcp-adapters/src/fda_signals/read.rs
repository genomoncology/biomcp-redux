//! Join FDA's currently listed reports with the shipped quarterly tables.
use super::{SPEC, decl::INDEX};
use crate::fda_html;
use biodata::{PartialDate, Text};
use biomcp_fetch::{Endpoint, Freshness, Leg, PathSegment, RequestError};
use biomcp_types::{DrugSafetySignal, Source};
use serde::Deserialize;
use std::{collections::BTreeMap, time::Duration};

const SOURCE: Source = Source::FdaSafetySignals;
const INDEX_READ: Endpoint = SPEC.get(INDEX).bytes(1024 * 1024).fresh(Freshness::Days(1));
const PAGE: Endpoint = SPEC
    .get("")
    .bytes(2 * 1024 * 1024)
    .fresh(Freshness::Days(30));
const PAGE_WAIT: Duration = Duration::from_secs(1);

#[derive(Deserialize)]
struct Seed {
    date: PartialDate,
    reports: Vec<SeedReport>,
    unread_archived_quarters: u32,
}

#[derive(Deserialize)]
struct SeedReport {
    quarter: String,
    path: String,
    table: String,
}

/// Quarterly rows and how much of the list was available to search.
#[derive(Debug)]
pub struct Signals {
    /// Rows, newest quarter first, in FDA's order within a quarter.
    pub items: Vec<DrugSafetySignal>,
    /// Snapshot date when the shipped tables contributed to the search.
    pub seed_date: Option<PartialDate>,
    /// Number of quarters with no readable table.
    pub unread_quarters: u32,
    /// Only the named quarter contributes rows and coverage.
    pub quarter_only: bool,
    /// The index failure when only the shipped list was available.
    pub index_error: Option<RequestError>,
}

/// Read FDA's current index and use shipped tables if a quarter cannot be refreshed yet.
pub fn read(leg: &Leg<'_>, query: Option<&str>) -> Result<Signals, RequestError> {
    if leg.disabled_source(SOURCE) {
        return Err(biomcp_fetch::SourceError::disabled(SOURCE).into());
    }
    let mut seed: Seed =
        serde_json::from_str(include_str!("seed.json")).map_err(|_| malformed())?;
    let quarter = query.and_then(quarter_key);
    if let Some(key) = &quarter {
        seed.reports
            .retain(|report| quarter_key(&report.quarter).as_ref() == Some(key));
    }
    // A shipped report already provides an exact FDA address. Read it directly
    // so the index request cannot consume the FDA quota before the table read.
    let (current, index_error) = match (&quarter, seed.reports.first()) {
        (Some(key), Some(report)) => (
            BTreeMap::from([(key.clone(), (report.path.clone(), report.quarter.clone()))]),
            None,
        ),
        _ => match fda_html::read(leg, &INDEX_READ, SOURCE, false).and_then(index_reports) {
            Ok(mut current) => {
                if let Some(key) = &quarter {
                    current.retain(|candidate, _| candidate == key);
                }
                (current, None)
            }
            Err(error) => (BTreeMap::new(), Some(error)),
        },
    };
    let mut signals = Signals {
        items: Vec::new(),
        seed_date: None,
        unread_quarters: 0,
        quarter_only: quarter.is_some(),
        index_error,
    };
    let mut spaced = false;
    let mut updated = BTreeMap::new();
    for (key, (path, quarter)) in current.into_iter().rev() {
        let result = if signals.quarter_only {
            page_rows(leg, &path, &quarter, false)
        } else {
            leg.dependency(&SPEC, PAGE_WAIT, |child| {
                page_rows(child, &path, &quarter, spaced)
            })
        };
        match result {
            Ok(rows) => {
                updated.insert(key, Some(rows));
            }
            Err(_) => {
                spaced = true;
                updated.insert(key, None);
            }
        }
    }
    for report in seed.reports {
        let key = quarter_key(&report.quarter).ok_or_else(malformed)?;
        let rows = updated.entry(key).or_default();
        if rows.is_none() {
            signals.seed_date = Some(seed.date);
            *rows = Some(decode(&report.table, &report.path, &report.quarter)?);
        }
    }
    signals.unread_quarters = if signals.quarter_only {
        u32::from(updated.values().all(Option::is_none))
    } else {
        seed.unread_archived_quarters
            + updated.values().filter(|rows| rows.is_none()).count() as u32
    };
    signals.items = updated.into_values().rev().flatten().flatten().collect();
    Ok(signals)
}

type Reports = BTreeMap<(Box<str>, u8), (String, String)>;

fn index_reports(body: String) -> Result<Reports, RequestError> {
    let reports: Reports = fda_html::links(&body)
        .filter_map(|(path, quarter)| Some((quarter_key(&quarter)?, (path.to_owned(), quarter))))
        .collect();
    if reports.is_empty() {
        return Err(malformed());
    }
    Ok(reports)
}

fn quarter_key(quarter: &str) -> Option<(Box<str>, u8)> {
    use crate::source_date::month;
    let (months, year) = quarter.rsplit_once(' ')?;
    crate::source_date::year(year)?;
    let (start, end) = months.split_once(['-', '–', '—'])?;
    let (start, end) = (month(start.trim())?, month(end.trim())?);
    // A quarter runs from its first month to its third.
    (matches!(start, 1 | 4 | 7 | 10) && end == start + 2).then(|| (year.into(), start / 3 + 1))
}

fn page_rows(
    leg: &Leg<'_>,
    path: &str,
    quarter: &str,
    cache_only: bool,
) -> Result<Vec<DrugSafetySignal>, RequestError> {
    let segments = path
        .trim_start_matches('/')
        .split('/')
        .map(PathSegment::new)
        .collect::<Result<Vec<_>, _>>()
        .map_err(RequestError::Input)?;
    let body = fda_html::read(
        leg,
        &PAGE.clone().with_segments(&segments),
        SOURCE,
        cache_only,
    )?;
    decode(&body, path, quarter)
}

fn decode(body: &str, path: &str, quarter: &str) -> Result<Vec<DrugSafetySignal>, RequestError> {
    let quarter = Text::new(quarter).map_err(|_| malformed())?;
    let url = if path.starts_with("https://") {
        Text::new(path)
    } else {
        Text::new(&format!("{}{path}", SPEC.base))
    }
    .map_err(|_| malformed())?;
    fda_html::rows(body, |[product, signal, info]| {
        product.to_ascii_lowercase().starts_with("product name")
            && signal.to_ascii_lowercase().contains("potential signal")
            && info
                .to_ascii_lowercase()
                .starts_with("additional information")
    })
    .map_err(|_| malformed())?
    .into_iter()
    .map(|[product, signal, additional_information]| {
        Ok(DrugSafetySignal {
            product: crate::native_text::admit(&product.text).map_err(|_| malformed())?,
            signal: crate::native_text::admit(&signal.text).map_err(|_| malformed())?,
            additional_information: additional_information.text.into(),
            quarter: quarter.clone(),
            url: url.clone(),
        })
    })
    .collect()
}

fn malformed() -> RequestError {
    biomcp_fetch::bad_reply(SOURCE, None)
}
