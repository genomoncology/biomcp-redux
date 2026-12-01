//! Date precision retained from PubMed summaries and article records.
use crate::source_date::{Month, Year, named_date};
use biodata::PartialDate;
use biomcp_fetch::BadReply;

pub(super) fn date(s: &str) -> Result<PartialDate, BadReply> {
    let (year, period, day) = parts(s)?;
    if is_period(period)? {
        return retained_year(year);
    }
    named_date(
        year,
        period,
        day,
        Year::Numeric,
        Month::AbbreviatedOrNumeric,
    )
}

/// A season or same-year month range supplies year precision.
pub(super) fn period_date(s: &str) -> Result<PartialDate, BadReply> {
    let (year, period, _) = parts(s)?;
    if is_period(period)? {
        retained_year(year)
    } else {
        Err(BadReply)
    }
}

fn parts(s: &str) -> Result<(&str, Option<&str>, Option<&str>), BadReply> {
    let mut words = s.split_whitespace();
    let year = words.next().ok_or(BadReply)?;
    let period = words.next();
    let day = words.next();
    if words.next().is_some()
        || day.is_some_and(|value| !value.parse::<u8>().is_ok_and(|day| (1..=31).contains(&day)))
    {
        return Err(BadReply);
    }
    Ok((year, period, day))
}

fn is_period(value: Option<&str>) -> Result<bool, BadReply> {
    let Some(value) = value else { return Ok(false) };
    const SEASONS: &[&str] = &["Spring", "Summer", "Fall", "Autumn", "Winter"];
    if SEASONS.iter().any(|name| name.eq_ignore_ascii_case(value)) {
        return Ok(true);
    }
    let Some((first, last)) = value.split_once('-') else {
        return Ok(false);
    };
    if first.len() != 3 || last.len() != 3 {
        return Ok(false);
    }
    Ok(month(first)? <= month(last)?)
}

fn retained_year(year: &str) -> Result<PartialDate, BadReply> {
    named_date(year, None, None, Year::Numeric, Month::AbbreviatedOrNumeric)
}

fn month(value: &str) -> Result<u8, BadReply> {
    Month::AbbreviatedOrNumeric.parse(value)
}
