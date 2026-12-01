//! Date precision retained from PubMed summaries and article records.
use biodata::PartialDate;
use biomcp_fetch::BadReply;

pub(super) fn date(s: &str) -> Result<PartialDate, BadReply> {
    let (year, period, day) = parts(s)?;
    if is_period(period)? {
        return retained_year(year);
    }
    let month = period.map(month).transpose()?;
    PartialDate::new(year, month, day).map_err(|_| BadReply)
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

fn parts(s: &str) -> Result<(u16, Option<&str>, Option<u8>), BadReply> {
    let mut words = s.split_whitespace();
    let year = words
        .next()
        .ok_or(BadReply)?
        .parse()
        .map_err(|_| BadReply)?;
    let period = words.next();
    let day = words
        .next()
        .map(str::parse)
        .transpose()
        .map_err(|_| BadReply)?;
    if words.next().is_some() || day.is_some_and(|day| !(1..=31).contains(&day)) {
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

fn retained_year(year: u16) -> Result<PartialDate, BadReply> {
    PartialDate::new(year, None, None).map_err(|_| BadReply)
}

pub(super) fn month(value: &str) -> Result<u8, BadReply> {
    value.parse().or_else(|_| {
        let index = [
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ]
        .iter()
        .position(|m| *m == value)
        .ok_or(BadReply)?;
        u8::try_from(index + 1).map_err(|_| BadReply)
    })
}
