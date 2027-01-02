//! Options whose value a source compares with words of its own.
use crate::{
    AdverseEventSearch, ArticleSearch, BiomarkerSearch, CellLineSearchCommand, DiagnosticSearch,
    DrugSearch, GrantSearch, GwasSearch, OrganizationSearch, TrialSearch, VariantSearch,
};

/// The options of `search ENTITY` that a source compares with its own words. A search that finds
/// nothing under one has not shown that there is none: the source may file it under other words
/// (1754). Each search states its own beside its definition; a test fails on an unstated one.
pub fn source_words(entity: &str) -> &'static [&'static str] {
    match entity {
        "adverse-event" => AdverseEventSearch::SOURCE_WORDS,
        "article" => ArticleSearch::SOURCE_WORDS,
        "biomarker" => BiomarkerSearch::SOURCE_WORDS,
        "cell-line" => CellLineSearchCommand::SOURCE_WORDS,
        "diagnostic" => DiagnosticSearch::SOURCE_WORDS,
        "drug" => DrugSearch::SOURCE_WORDS,
        "grant" => GrantSearch::SOURCE_WORDS,
        "gwas" => GwasSearch::SOURCE_WORDS,
        "organization" => OrganizationSearch::SOURCE_WORDS,
        "trial" => TrialSearch::SOURCE_WORDS,
        "variant" => VariantSearch::SOURCE_WORDS,
        _ => &[],
    }
}
