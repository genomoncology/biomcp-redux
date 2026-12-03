//! Adverse event services retain independent third-party terminology policy.
/// Component declarations and whole-leg admission before I/O.
pub mod components;
/// FDA receipt-date report counts shared by FAERS and MAUDE.
pub mod received;
/// Canonical FAERS service declaration.
pub use crate::faers::SPEC as FAERS;
/// Canonical MAUDE service declaration.
pub use crate::maude::SPEC as MAUDE;

// Both report services share the publisher's exceptions, without granting component rights.
pub(crate) const FDA_TERMS: biomcp_fetch::Terms = crate::openfda::TERMS;

pub(crate) fn report_date(text: Box<str>, width: usize) -> biodata::ReportDate {
    if text.len() == width
        && text.bytes().all(|byte| byte.is_ascii_digit())
        && let Ok(date) = crate::source_date::named_date(&text[..4], text.get(4..6), text.get(6..8))
    {
        return biodata::ReportDate::Date(date);
    }
    biodata::ReportDate::SourceText(text)
}

/// Return the original compact spelling for a date in an openFDA search or detail header.
pub fn report_date_text(date: &biodata::ReportDate) -> Box<str> {
    match date {
        biodata::ReportDate::Date(date) => date.to_string().replace('-', "").into(),
        biodata::ReportDate::SourceText(text) => text.clone(),
    }
}
