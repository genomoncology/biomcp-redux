//! Report source wording per retained registry row, without assessing eligibility.
use biomcp_adapters::ctgov::{GeneContext, GeneMention};
use biomcp_types::{
    DrugSearch, Request, Source, SourceNotice, SourceOutcome, StepKind, TrialSearch,
};

/// Say that a text of one gene-shaped word also matches places, and offer the gene search. Asked
/// of any word, 34 of 35 texts with an abbreviation would carry this (HIV, NSCLC, MRI); 1715.
pub(super) fn offer_gene(
    query: &TrialSearch,
    fresh: bool,
    source: &mut SourceOutcome,
    outcome: &mut crate::Outcome,
) {
    let Some(search) = query.as_gene_search() else {
        return;
    };
    if let Some(gene) = search.gene() {
        source.guide(format!(
            "ClinicalTrials.gov also searches this text in the places and names of a trial's \
             sites. If {gene} is a gene, search with --gene {gene}."
        ));
    }
    outcome.next.push(crate::next::Step::run(
        StepKind::Disambiguate,
        &[query.source().source()],
        Request::SearchTrial(search),
        fresh,
    ));
}

/// Lead from the first page of a gene's trials to the drugs against it: a trial can name only one
/// of those, and searching their names here too would drown the gene (1688).
pub(super) fn offer_drugs(
    cx: &crate::Ctx<'_>,
    query: &TrialSearch,
    gene: Option<&str>,
    source: &mut SourceOutcome,
    outcome: &mut crate::Outcome,
) {
    let first = query.next_page().is_none() && query.offset() == 0;
    let Some(gene) = gene.filter(|_| first && super::lists_trials(query) && !query.count_only())
    else {
        return;
    };
    if cx.fetch.disabled(Source::Ncit) {
        return;
    }
    let target = crate::next::checked(
        biodata::Text::new(gene),
        Source::Ncit,
        &mut outcome.problems,
    );
    if let Some(target) = target
        && let Some(drugs) = crate::next::checked(
            DrugSearch::against(target),
            Source::Ncit,
            &mut outcome.problems,
        )
    {
        source.guide(format!(
            "Trials that name only a drug against {gene}, not the gene, can be missing here; \
             search drug --target {gene} lists such drugs."
        ));
        outcome.next.push(crate::next::Step::run(
            StepKind::Pivot,
            &[Source::Ncit],
            Request::SearchDrug(drugs),
            cx.fresh,
        ));
    }
}

/// Say once how far the total can be trusted, then what each row says.
pub(super) fn append(
    gene: &str,
    contexts: &[GeneContext],
    rows: usize,
    source: &mut SourceOutcome,
) {
    let unnamed = contexts
        .iter()
        .filter(|row| matches!(row.mention, GeneMention::NotMentioned))
        .count();
    if unnamed > 0 {
        let counted = match (unnamed, rows) {
            (1, 1) => "The trial here doesn't".to_owned(),
            (1, _) => format!("1 of the {rows} trials here doesn't"),
            _ => format!("{unnamed} of the {rows} trials here don't"),
        };
        source.guide(format!(
            "{counted} write {gene} as a word in the returned protocol fields. The \
             total also counts trials that ClinicalTrials.gov matches by a word it takes for \
             {gene}, or by the class of a trial's drug."
        ));
    }
    for context in contexts {
        let id = context.nct_id;
        let message = match &context.mention {
            GeneMention::ExclusionOnly { context } => format!(
                "Trial {id}: {gene} appears only under the registered exclusion-criteria heading \
                 in the returned protocol fields: \"{context}\". This is not an eligibility assessment."
            ),
            GeneMention::NegativeContext { field, context } => format!(
                "Trial {id}: the registered {field} contains \"{context}\". \
                 Gene-word matching does not establish eligibility."
            ),
            GeneMention::NotMentioned => format!(
                "Trial {id}: {gene} is not mentioned as an exact word in the returned protocol fields. \
                 Registry text matching does not establish a gene link or eligibility."
            ),
        };
        source.notices.push(SourceNotice::RequestGuidance {
            data_date: None,
            message: message.into(),
            retry_after_seconds: None,
        });
    }
}
