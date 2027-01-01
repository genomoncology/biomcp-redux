//! Native Cellosaurus search terms shared by pages, counts and the displayed variants.
use super::{CellLineSearchCommand, Leg, RequestError, candidates, literal, sections};
use biodata::{GeneSymbol, HgncId};

/// A gene resolved by HGNC. Only a name also asks for variants without HGNC IDs.
#[derive(Clone, Copy, Debug)]
pub struct GeneFilter<'a> {
    /// The identifier on human sequence variations.
    pub hgnc: HgncId,
    /// Approved label for variants without HGNC IDs.
    pub label: Option<&'a GeneSymbol>,
}

/// The native query for a search's literal text and fields.
pub(super) fn search_query(
    q: &CellLineSearchCommand,
    resolved: Option<GeneFilter<'_>>,
    accession: bool,
) -> String {
    let mut terms = Vec::new();
    if let Some(text) = q.query() {
        terms.push(literal(
            if accession { "ac" } else { "idsy" },
            text.as_str(),
        ));
    }
    // Native fields, including their source ontology identifiers; no local disease inference.
    // https://api.cellosaurus.org/api-fields documents ox and the NCIt-only din field.
    for (field, value) in [("ox", q.species()), ("din", q.disease())] {
        if let Some(value) = value {
            terms.push(literal(field, value.as_str()));
        }
    }
    // Cellosaurus records HGNC IDs even when a variant still carries an older symbol.
    // Keep the label alternative inside every other filter, including mutations.
    if let Some(gene) = resolved {
        let number = literal("var", &gene.hgnc.to_string());
        terms.push(match gene.label {
            Some(symbol) => format!("({number} OR ({}))", label_query(symbol, gene.hgnc)),
            None => number,
        });
    } else if let Some(gene) = q.gene() {
        terms.push(literal("var", gene.as_str()));
    }
    for spellings in q.mutation_terms() {
        let any: Vec<_> = spellings
            .iter()
            .map(|value| literal("var", value.as_str()))
            .collect();
        terms.push(match any.as_slice() {
            [one] => one.clone(),
            _ => format!("({})", any.join(" OR ")),
        });
    }
    // The hi field names a line's parent, so filtering here keeps source paging correct.
    if q.exclude_derived() {
        terms.push("NOT hi:*".to_owned());
    }
    terms.join(" AND ")
}

fn label_query(symbol: &GeneSymbol, hgnc: HgncId) -> String {
    format!(
        "{} AND NOT {}",
        literal("var", symbol.as_str()),
        literal("var", &hgnc.to_string())
    )
}

// The var index includes notes and mutation text. Check only the extra lines the
// symbol finds beyond this HGNC ID. A line may mix HGNC and other gene registries.
// Keep mutations independent: Cellosaurus can match one on a separate variant.
pub(super) fn exclude_unlinked(
    leg: &Leg<'_>,
    query: &mut String,
    symbol: &GeneSymbol,
    filter: GeneFilter<'_>,
) -> Result<(), RequestError> {
    const ROWS: u32 = 200;
    let labels = label_query(symbol, filter.hgnc);
    let mut offset = 0;
    loop {
        let shown = sections::Wanted {
            gene: None,
            resolved: Some(filter),
            mutations: &[],
        };
        let page = candidates(leg, &labels, ROWS, Some(offset), Some(shown), None)?;
        for row in page.items {
            let id = row.identity.accession.as_str();
            // An unreadable cross-reference cannot rule a line out.
            if row.variations.is_some_and(|v| v.total == 0)
                && !page
                    .problems
                    .iter()
                    .any(|p| p.record.as_ref().is_none_or(|record| record.as_str() == id))
            {
                query.push_str(" AND NOT ");
                query.push_str(&literal("ac", id));
            }
        }
        if page.received < ROWS {
            return Ok(());
        }
        offset += ROWS;
    }
}
