//! A name search says when its results include derived lines, and how to leave them out (1639).
//! The source's order stays, and the reply that brought the rows names their parents.
use super::{Outcome, run};
use biomcp_types::{CellLineSearchCommand, Request, Source, StepKind};

/// The step comes first, before today's steps. It is not a disambiguate step, so a caller that
/// takes the first of those still gets a cell line.
pub(super) fn say(out: &mut Outcome, query: &CellLineSearchCommand, total: Option<u64>) {
    if let Some(source) = out
        .sources
        .iter_mut()
        .find(|source| source.source == Source::Cellosaurus)
    {
        let matched = total.map_or_else(
            || "The matches include".to_owned(),
            |total| format!("{total} lines matched, including"),
        );
        source.guide(format!(
            "{matched} lines derived from other lines; --exclude-derived shows only original lines."
        ));
    }
    out.next.insert(
        0,
        crate::next::Step::new(
            StepKind::Configure,
            &[Source::Cellosaurus],
            run(Request::SearchCellLine(query.without_derived())),
        ),
    );
}
