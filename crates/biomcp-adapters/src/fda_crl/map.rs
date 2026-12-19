use super::raw;
use crate::{
    mapped::{Mapped, field_text, push_problem, record},
    raw::Field,
};
use biodata::{DocumentText, PublisherDate, Text};
use biomcp_types::{DrugCrlHeader, Problem, Source};

const SOURCE: Source = Source::FdaCrl;

/// One mapped complete response letter header paired with its verbatim text, when supplied.
#[derive(Debug)]
pub struct Letter {
    /// Published letter metadata; company representative contact fields are omitted.
    pub header: DrugCrlHeader,
    /// Full verbatim letter text as openFDA published it, before mechanical fragment splitting.
    pub text: Option<DocumentText>,
}

fn record_id(row: &raw::Record) -> Option<Text> {
    if let Some(name) = row.file_name.as_ref().and_then(Field::as_ref)
        && let Some(id) = record(name)
    {
        return Some(id);
    }
    row.application_number
        .as_ref()
        .and_then(Field::as_ref)
        .and_then(|items| items.iter().find_map(Field::as_ref))
        .and_then(record)
}

fn letter_date(
    value: Option<Field<String>>,
    id: Option<Text>,
    problems: &mut Vec<Problem>,
) -> Option<PublisherDate> {
    match value? {
        Field::Value(text) => {
            let parsed =
                match crate::source_date::NumericDate::MonthFirstSlashOrDash.parse(text.trim()) {
                    Some(Ok(day)) => Some(day),
                    _ => {
                        push_problem(problems, SOURCE, id, "letter_date");
                        None
                    }
                };
            Some(PublisherDate::read(&text, parsed))
        }
        Field::Invalid(_) => {
            push_problem(problems, SOURCE, id, "letter_date");
            None
        }
    }
}

fn text_list(
    problems: &mut Vec<Problem>,
    id: Option<Text>,
    field: &str,
    value: Option<Field<Vec<Field<String>>>>,
) -> Box<[Text]> {
    let Some(value) = value else {
        return Box::default();
    };
    match value {
        Field::Value(items) => items
            .into_iter()
            .filter_map(|item| field_text(problems, SOURCE, id.clone(), field, Some(item)))
            .collect(),
        Field::Invalid(_) => {
            push_problem(problems, SOURCE, id, field);
            Box::default()
        }
    }
}

pub(super) fn mapped(row: raw::Record) -> Mapped<Letter> {
    let mut problems = Vec::new();
    let id = record_id(&row);
    let application_numbers = text_list(
        &mut problems,
        id.clone(),
        "application_number",
        row.application_number,
    );
    let letter_date = letter_date(row.letter_date, id.clone(), &mut problems);
    let approver_center = text_list(
        &mut problems,
        id.clone(),
        "approver_center",
        row.approver_center,
    );
    let text = match row.text {
        Some(Field::Value(value)) if !value.is_empty() => Some(DocumentText::from(value)),
        Some(Field::Value(_)) | None => None,
        Some(Field::Invalid(_)) => {
            push_problem(&mut problems, SOURCE, id.clone(), "text");
            None
        }
    };
    let mut optional = |field, value| field_text(&mut problems, SOURCE, id.clone(), field, value);
    let header = DrugCrlHeader {
        application_numbers,
        letter_date,
        letter_type: optional("letter_type", row.letter_type),
        approval_status: optional("approval_status", row.approval_status),
        company_name: optional("company_name", row.company_name),
        file_name: optional("file_name", row.file_name),
        approver_name: optional("approver_name", row.approver_name),
        approver_title: optional("approver_title", row.approver_title),
        approver_center,
    };
    Mapped {
        value: Letter { header, text },
        problems,
        refusals: crate::Refusal::None,
    }
}
