//! Calendar components shared by adapters whose sources publish non-ISO dates.
use biodata::PartialDate;
use biomcp_fetch::BadReply;

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

pub(crate) fn month_name(month: usize) -> Option<&'static str> {
    MONTHS.get(month.checked_sub(1)?).copied()
}

#[derive(Clone, Copy)]
pub(crate) enum Month {
    Abbreviated,
    Full,
    Named,
    AbbreviatedOrNumeric,
}

impl Month {
    pub(crate) fn parse(self, value: &str) -> Result<u8, BadReply> {
        if matches!(self, Self::AbbreviatedOrNumeric)
            && let Ok(month) = value.parse()
        {
            return Ok(month);
        }
        MONTHS
            .iter()
            .zip(1..=12)
            .find_map(|(name, number)| {
                let short = &name[..3];
                match self {
                    Self::Abbreviated | Self::AbbreviatedOrNumeric => short == value,
                    Self::Full => *name == value,
                    Self::Named => {
                        name.eq_ignore_ascii_case(value) || short.eq_ignore_ascii_case(value)
                    }
                }
                .then_some(number)
            })
            .ok_or(BadReply)
    }
}

#[derive(Clone, Copy)]
pub(crate) enum Year {
    Numeric,
    FourDigits,
    PurpleBook,
}

impl Year {
    fn parse(self, value: &str) -> Result<u16, BadReply> {
        match self {
            Self::Numeric => value.parse().map_err(|_| BadReply),
            Self::FourDigits => digits(value, 4..=4).ok_or(BadReply),
            Self::PurpleBook => {
                let year = value.parse::<u16>().map_err(|_| BadReply)?;
                Ok(if value.len() == 2 { 2000 + year } else { year })
            }
        }
    }
}

pub(crate) fn named_date(
    year: &str,
    month: Option<&str>,
    day: Option<&str>,
    year_format: Year,
    month_format: Month,
) -> Result<PartialDate, BadReply> {
    let month = month.map(|value| month_format.parse(value)).transpose()?;
    let day = day.map(str::parse).transpose().map_err(|_| BadReply)?;
    PartialDate::new(year_format.parse(year)?, month, day).map_err(|_| BadReply)
}

#[derive(Clone, Copy)]
pub(crate) enum NumericDate {
    MonthFirstSlash,
    MonthFirstSlashOrDash,
    DayFirstSlash,
}

impl NumericDate {
    /// A recognized numeric spelling produces either a calendar day or a value error.
    pub(crate) fn parse(self, text: &str) -> Option<Result<PartialDate, biodata::Error>> {
        let (separators, width): (&[_], _) = match self {
            Self::MonthFirstSlash => (&['/'], 1..=2),
            Self::MonthFirstSlashOrDash => (&['/', '-'], 1..=2),
            Self::DayFirstSlash => (&['/'], 2..=2),
        };
        let mut parts = text.split(separators);
        let (first, second, year) = (parts.next()?, parts.next()?, parts.next()?);
        if parts.next().is_some() {
            return None;
        }
        let first = digits(first, width.clone())?;
        let second = digits(second, width)?;
        let (month, day) = match self {
            Self::DayFirstSlash => (second, first),
            _ => (first, second),
        };
        Some(PartialDate::new(
            digits(year, 4..=4)?,
            Some(month),
            Some(day),
        ))
    }
}

fn digits<T: std::str::FromStr>(value: &str, width: std::ops::RangeInclusive<usize>) -> Option<T> {
    if !width.contains(&value.len()) || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    value.parse().ok()
}

#[cfg(test)]
mod tests;
