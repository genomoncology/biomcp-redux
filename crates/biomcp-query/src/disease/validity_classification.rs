//! The labels in the publishers' validity and submissions exports.
use biodata::Text;
use biomcp_types::{Source, UsageError};

type Label = (&'static str, fn() -> Text);

macro_rules! labels {
    ($($label:literal),+ $(,)?) => {
        &[$(($label, || biodata::text!($label))),+]
    };
}

// https://search.clinicalgenome.org/kb/gene-validity/download
const CLINGEN: &[Label] = labels![
    "Definitive",
    "Disputed",
    "Limited",
    "Moderate",
    "No Known Disease Relationship",
    "Refuted",
    "Strong",
];

// https://thegencc.org/statistics
const GENCC: &[Label] = labels![
    "Animal Model Only",
    "Definitive",
    "Disputed Evidence",
    "Limited",
    "Moderate",
    "No Known Disease Relationship",
    "Refuted Evidence",
    "Strong",
    "Supportive",
];

const VOCABULARIES: [(Source, &[Label]); 2] = [(Source::ClinGen, CLINGEN), (Source::Gencc, GENCC)];

/// The listed spelling of a requested label, or a refusal naming each publisher's labels.
pub(super) fn listed(value: &Text) -> Result<Text, UsageError> {
    VOCABULARIES
        .iter()
        .flat_map(|(_, labels)| *labels)
        .find(|(label, _)| value.as_str().eq_ignore_ascii_case(label))
        .map(|(_, text)| text())
        .ok_or_else(|| UsageError::DiseaseValidityClassification {
            by_source: VOCABULARIES
                .into_iter()
                .map(|(source, labels)| {
                    let labels = labels.iter().map(|(_, text)| text()).collect();
                    (source.to_string(), labels)
                })
                .collect(),
        })
}

/// Whether the publisher's list holds this label as the export spells it.
pub(super) fn is_listed(source: Source, label: &str) -> bool {
    VOCABULARIES
        .iter()
        .filter(|(listed, _)| *listed == source)
        .flat_map(|(_, labels)| *labels)
        .any(|(listed, _)| *listed == label)
}
