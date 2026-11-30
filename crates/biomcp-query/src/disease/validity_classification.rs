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

pub(super) fn refusal(value: &Text) -> Option<UsageError> {
    let known = VOCABULARIES
        .iter()
        .flat_map(|(_, labels)| *labels)
        .any(|(label, _)| value.as_str().eq_ignore_ascii_case(label));
    (!known).then(|| UsageError::DiseaseValidityClassification {
        by_source: VOCABULARIES
            .into_iter()
            .map(|(source, labels)| {
                let labels = labels.iter().map(|(_, text)| text()).collect();
                (source.to_string(), labels)
            })
            .collect(),
    })
}
