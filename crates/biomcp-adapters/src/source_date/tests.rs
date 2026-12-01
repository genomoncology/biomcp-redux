use super::{Month, NumericDate, Year, named_date};

#[test]
fn source_month_spellings_and_date_precision() {
    use Month::{Abbreviated, AbbreviatedOrNumeric, Full, Named};
    let forms = [
        (
            Year::FourDigits,
            Abbreviated,
            "2024",
            Some("Feb"),
            None,
            "2024-02",
        ),
        (
            Year::Numeric,
            AbbreviatedOrNumeric,
            "2024",
            None,
            None,
            "2024",
        ),
        (
            Year::Numeric,
            AbbreviatedOrNumeric,
            "2024",
            Some("2"),
            Some("29"),
            "2024-02-29",
        ),
        (
            Year::Numeric,
            Abbreviated,
            "2024",
            Some("Feb"),
            Some("9"),
            "2024-02-09",
        ),
        (
            Year::PurpleBook,
            Named,
            "24",
            Some("FEB"),
            Some("29"),
            "2024-02-29",
        ),
        (
            Year::PurpleBook,
            Named,
            "2024",
            Some("february"),
            Some("29"),
            "2024-02-29",
        ),
        (
            Year::Numeric,
            Full,
            "2024",
            Some("February"),
            None,
            "2024-02",
        ),
    ];
    for (year_format, month_format, year, month, day, iso) in forms {
        assert_eq!(
            named_date(year, month, day, year_format, month_format).ok(),
            iso.parse().ok()
        );
    }
    assert!(Abbreviated.parse("February").is_err());
    assert!(Full.parse("Feb").is_err());
    assert!(named_date("24", Some("Feb"), None, Year::FourDigits, Abbreviated).is_err());
}

#[test]
fn numeric_dates_distinguish_bad_shape_from_bad_calendar_values() {
    use NumericDate::{DayFirstSlash, MonthFirstSlash, MonthFirstSlashOrDash};
    for (format, text) in [
        (MonthFirstSlash, "2/29/2024"),
        (MonthFirstSlash, "02/29/2024"),
        (MonthFirstSlashOrDash, "02-29-2024"),
        (MonthFirstSlashOrDash, "02/29-2024"),
        (DayFirstSlash, "29/02/2024"),
    ] {
        assert_eq!(
            format.parse(text).and_then(Result::ok),
            "2024-02-29".parse().ok()
        );
    }
    assert!(
        MonthFirstSlash
            .parse("02/29/2023")
            .is_some_and(|date| date.is_err())
    );
    for text in [
        "02/29/24",
        "02/29/ 2024",
        "+2/29/2024",
        "02/29/2024/1",
        "０2/29/2024",
    ] {
        assert!(MonthFirstSlash.parse(text).is_none(), "{text}");
    }
    assert!(MonthFirstSlash.parse("02-29-2024").is_none());
    assert!(DayFirstSlash.parse("9/02/2024").is_none());
}
