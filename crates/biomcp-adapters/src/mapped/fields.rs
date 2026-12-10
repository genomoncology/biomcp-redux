//! Admit typed source fields while retaining their problems.
#[cfg(feature = "fetch")]
use super::Problems;
use super::push_problem;
#[cfg(feature = "fetch")]
use crate::raw::Field;
#[cfg(feature = "fetch")]
use biodata::Text;
use biomcp_types::Problem;

/// Convert one present optional provider field, preserving invalid shapes as problems.
pub(crate) fn field_text(
    problems: &mut Vec<Problem>,
    source: biomcp_types::Source,
    record: Option<biodata::Text>,
    field: &str,
    value: Option<crate::raw::Field<String>>,
) -> Option<biodata::Text> {
    checked_field_text(
        problems,
        source,
        record,
        field,
        value,
        crate::native_text::admit,
    )
}

/// Preserve strict admission for native source codes and identities.
pub(crate) fn field_code_text(
    problems: &mut Vec<Problem>,
    source: biomcp_types::Source,
    record: Option<biodata::Text>,
    field: &str,
    value: Option<crate::raw::Field<String>>,
) -> Option<biodata::Text> {
    checked_field_text(problems, source, record, field, value, biodata::Text::new)
}

fn checked_field_text(
    problems: &mut Vec<Problem>,
    source: biomcp_types::Source,
    record: Option<biodata::Text>,
    field: &str,
    value: Option<crate::raw::Field<String>>,
    admit: impl Fn(&str) -> Result<biodata::Text, biodata::Error>,
) -> Option<biodata::Text> {
    match value?.value().map(|s| admit(&s)) {
        Some(Ok(value)) => Some(value),
        _ => {
            push_problem(problems, source, record, field);
            None
        }
    }
}

#[cfg(feature = "fetch")]
pub(crate) fn optional_text(
    raw: Option<Field<String>>,
    field: &str,
    cx: &mut Problems,
) -> Option<Text> {
    field_text(&mut cx.list, cx.source, cx.record.clone(), field, raw)
}
#[cfg(feature = "fetch")]
pub(crate) fn optional_texts(
    raw: Option<Field<Vec<Field<String>>>>,
    field: &str,
    cx: &mut Problems,
) -> Box<[Text]> {
    cx.fields(field, raw)
        .into_vec()
        .into_iter()
        .filter_map(|value| cx.text(field, Some(&value)))
        .collect()
}
#[cfg(feature = "fetch")]
pub(crate) fn optional_pmids(
    raw: Option<Field<Vec<Field<String>>>>,
    field: &str,
    cx: &mut Problems,
) -> Box<[biodata::Pmid]> {
    cx.fields(field, raw)
        .into_vec()
        .into_iter()
        .filter_map(|value| cx.optional(field, Some(value.parse())))
        .collect()
}
