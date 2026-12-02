//! Join FDA's currently listed reports with the shipped quarterly tables.
use super::{
    SPEC, archive,
    decl::{INDEX, SOURCE},
};
use crate::fda_html;
use biodata::{PartialDate, Text};
use biomcp_fetch::{Endpoint, Freshness, Leg, PathSegment, RequestError};
use biomcp_types::DrugSafetySignal;
use serde::Deserialize;
use std::{collections::BTreeMap, time::Duration};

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
    /// FDA-listed quarters whose tables could not be read.
    pub unread: Vec<String>,
    /// Only the named quarter contributes rows and coverage.
    pub quarter_only: bool,
    /// A named quarter outside the published inventory.
    pub unpublished: Option<String>,
    /// The active index failure when only the shipped list was available.
    pub index_error: Option<RequestError>,
    pub(super) read_error: Option<RequestError>,
}

pub(super) type Quarter = (u16, u8);
pub(super) type Reports = BTreeMap<Quarter, Report>;

pub(super) struct Report {
    pub path: String,
    pub quarter: String,
    pub archived: bool,
}

/// Read the active index and use admitted archive tables from the transport cache.
pub fn read(leg: &Leg<'_>, query: Option<&str>) -> Result<Signals, RequestError> {
    gather(leg, query.and_then(quarter_key), false)
}

pub(super) fn gather(
    leg: &Leg<'_>,
    quarter: Option<Quarter>,
    syncing: bool,
) -> Result<Signals, RequestError> {
    if leg.disabled_source(SOURCE) {
        return Err(biomcp_fetch::SourceError::disabled(SOURCE).into());
    }
    let (seed_date, seed_by_quarter) = shipped_reports()?;
    let (mut reports, index_error) = reports(leg, quarter, &seed_by_quarter, syncing)?;
    let unpublished = quarter
        .filter(|key| !reports.contains_key(key) && (index_error.is_none() || in_future(leg, *key)))
        .map(archive::identifier);
    if let Some(key) = quarter {
        reports.retain(|candidate, _| *candidate == key);
    }

    let mut signals = Signals {
        items: Vec::new(),
        seed_date: None,
        unread: Vec::new(),
        quarter_only: quarter.is_some(),
        unpublished,
        index_error,
        read_error: None,
    };
    let mut spaced = false;
    for (key, report) in reports.into_iter().rev() {
        let fallback = seed_by_quarter.get(&key);
        let access = if syncing {
            if fallback.is_some() {
                Access::Cached
            } else {
                Access::Direct
            }
        } else if report.archived || spaced && quarter.is_none() {
            Access::Cached
        } else if quarter.is_some() {
            Access::Direct
        } else {
            Access::Opportunistic
        };
        let rows = report_rows(leg, &report, access);
        match (rows, fallback) {
            (Ok(rows), _) => signals.items.extend(rows),
            (Err(_), Some(report)) => {
                spaced |= !syncing && !report.path.starts_with("https://");
                signals.seed_date = Some(seed_date);
                signals
                    .items
                    .extend(decode(&report.table, &report.path, &report.quarter)?);
            }
            (Err(error), None) => {
                signals.read_error.get_or_insert(error);
                spaced |= !report.archived;
                signals.unread.push(archive::identifier(key));
            }
        }
    }
    if let Some(key) = quarter
        && signals.items.is_empty()
        && signals.unpublished.is_none()
        && signals.index_error.is_some()
        && signals.unread.is_empty()
    {
        signals.unread.push(archive::identifier(key));
    }
    Ok(signals)
}

fn shipped_reports() -> Result<(PartialDate, BTreeMap<Quarter, SeedReport>), RequestError> {
    let seed: Seed = serde_json::from_str(include_str!("seed.json")).map_err(|_| malformed())?;
    let reports = seed
        .reports
        .into_iter()
        .map(|report| Ok((quarter_key(&report.quarter).ok_or_else(malformed)?, report)))
        .collect::<Result<_, RequestError>>()?;
    Ok((seed.date, reports))
}

pub(super) fn archive_ready(leg: &Leg<'_>) -> Result<bool, RequestError> {
    let Ok(reports) = archive::inventory(leg, true) else {
        return Ok(false);
    };
    let (_, seed) = shipped_reports()?;
    Ok(reports.into_iter().all(|(key, report)| {
        seed.contains_key(&key) || report_rows(leg, &report, Access::Cached).is_ok()
    }))
}

fn reports(
    leg: &Leg<'_>,
    quarter: Option<Quarter>,
    seed: &BTreeMap<Quarter, SeedReport>,
    syncing: bool,
) -> Result<(Reports, Option<RequestError>), RequestError> {
    if let Some(key) = quarter
        && let Some(report) = seed.get(&key)
    {
        // The shipped address avoids spending the FDA quota on the index first.
        return Ok((BTreeMap::from([(key, seeded_report(report))]), None));
    }
    let active = fda_html::read(leg, &INDEX_READ, SOURCE, false).and_then(index_reports);
    let (active, error) = match active {
        Ok(active) => (active, None),
        Err(error) if syncing => return Err(error),
        Err(error) => (Reports::new(), Some(error)),
    };
    // An index cache miss should not make a retained active table look failed.
    let mut reports = if syncing {
        archive::inventory(leg, false)?
    } else {
        leg.dependency(&SPEC, PAGE_WAIT, |child| archive::inventory(child, true))
            .or_else(|_| archive::shipped())?
    };
    reports.extend(active);
    for (key, report) in seed {
        reports.entry(*key).or_insert_with(|| seeded_report(report));
    }
    Ok((reports, error))
}

fn seeded_report(report: &SeedReport) -> Report {
    Report {
        path: report.path.clone(),
        quarter: report.quarter.clone(),
        archived: report.path.starts_with("https://") && !report.path.starts_with(SPEC.base),
    }
}

#[derive(Clone, Copy)]
enum Access {
    Cached,
    Direct,
    Opportunistic,
}

fn report_rows(
    leg: &Leg<'_>,
    report: &Report,
    access: Access,
) -> Result<Vec<DrugSafetySignal>, RequestError> {
    if report.archived && !report.path.starts_with('/') && !report.path.starts_with(SPEC.base) {
        return archive::table(leg, report, matches!(access, Access::Cached));
    }
    if matches!(access, Access::Direct) {
        page_rows(leg, &report.path, &report.quarter, false)
    } else {
        leg.dependency(&SPEC, PAGE_WAIT, |child| {
            page_rows(
                child,
                &report.path,
                &report.quarter,
                matches!(access, Access::Cached),
            )
        })
    }
}

fn in_future(leg: &Leg<'_>, (year, quarter): Quarter) -> bool {
    let (now_year, month) = leg.utc_month();
    (i64::from(year), i64::from(quarter)) >= (now_year, (month - 1) / 3 + 1)
}

fn index_reports(body: String) -> Result<Reports, RequestError> {
    let reports: Reports = fda_html::links(&body)
        .filter_map(|(path, quarter)| {
            Some((
                quarter_key(&quarter)?,
                Report {
                    path: path.into(),
                    quarter,
                    archived: false,
                },
            ))
        })
        .collect();
    if reports.is_empty() {
        Err(malformed())
    } else {
        Ok(reports)
    }
}

pub(super) fn quarter_key(quarter: &str) -> Option<Quarter> {
    use crate::source_date::month;
    let (months, year) = quarter.trim().rsplit_once(' ')?;
    let year = crate::source_date::year(year)?;
    let months = months.trim();
    if let [b'Q' | b'q', digit @ b'1'..=b'4'] = months.as_bytes() {
        return Some((year, digit - b'0'));
    }
    let (start, end) = months.split_once(['-', '–', '—'])?;
    let (start, end) = (month(start.trim())?, month(end.trim())?);
    (matches!(start, 1 | 4 | 7 | 10) && end == start + 2).then_some((year, start / 3 + 1))
}

fn page_rows(
    leg: &Leg<'_>,
    path: &str,
    quarter: &str,
    cache_only: bool,
) -> Result<Vec<DrugSafetySignal>, RequestError> {
    let path = path.strip_prefix(SPEC.base).unwrap_or(path);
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

pub(super) fn decode(
    body: &str,
    path: &str,
    quarter: &str,
) -> Result<Vec<DrugSafetySignal>, RequestError> {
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

pub(super) fn malformed() -> RequestError {
    biomcp_fetch::bad_reply(SOURCE, None)
}
