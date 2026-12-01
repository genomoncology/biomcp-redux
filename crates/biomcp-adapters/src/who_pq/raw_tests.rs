//! Made-up date cells: the private row mapper reads WHO dates without a source export.
use super::Native;
use biomcp_types::{DrugWhoRow, WhoDateStatus};

fn row(date: &str) -> Result<DrugWhoRow, biodata::Error> {
    Ok(Native {
        reference: biodata::Text::new("SYN-0001")?,
        inn: "Synthetic Tablet 1mg".into(),
        product_type: "".into(),
        therapeutic_area: "".into(),
        applicant: "".into(),
        dosage_form: "".into(),
        basis_of_listing: "".into(),
        date: date.into(),
    }
    .into())
}

#[test]
fn date_cells_read_as_iso_or_say_why_not() -> Result<(), biodata::Error> {
    for (cell, iso, status) in [
        ("19  Oct,  2014", Some("2014-10-19"), None),
        ("", None, Some(WhoDateStatus::NotPublished)),
        ("  ", None, Some(WhoDateStatus::NotPublished)),
        ("2014-10-19", None, Some(WhoDateStatus::Unreadable)),
        ("31  Feb,  2014", None, Some(WhoDateStatus::Unreadable)),
    ] {
        let row = row(cell)?;
        assert_eq!(row.date_of_prequalification.as_ref(), cell, "{cell:?}");
        assert_eq!(
            row.prequalified_on.map(|date| date.to_string()).as_deref(),
            iso,
            "{cell:?}"
        );
        assert_eq!(row.prequalified_on_status, status, "{cell:?}");
    }
    Ok(())
}

#[test]
fn areas_match_whole_words_ignoring_case() -> Result<(), biodata::Error> {
    let row = |area: &str| -> Result<Native, biodata::Error> {
        Ok(Native {
            reference: biodata::Text::new("SYN-0001")?,
            inn: "Synthetic Tablet 1mg".into(),
            product_type: "".into(),
            therapeutic_area: area.into(),
            applicant: "".into(),
            dosage_form: "".into(),
            basis_of_listing: "".into(),
            date: "".into(),
        })
    };
    for (area, query, expected) in [
        ("Oncology", "oncology", true),
        ("HIV/AIDS", "HIV", true),
        ("Hepatitis B and C", "hepatitis b", true),
        ("Oncology", "onco", false),
        ("TB skin tests", "tuberculosis", false),
        ("", "oncology", false),
    ] {
        assert_eq!(row(area)?.in_area(query), expected, "{area:?} {query:?}");
    }
    Ok(())
}

use crate::source_date::{Month, NumericDate, Year, named_date};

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
            named_date(year, month, day, year_format, month_format)
                .expect("valid named date")
                .to_string(),
            iso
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
            format
                .parse(text)
                .expect("recognized spelling")
                .expect("valid date")
                .to_string(),
            "2024-02-29"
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
