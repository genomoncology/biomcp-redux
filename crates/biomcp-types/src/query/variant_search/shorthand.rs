//! Parse and build checked gene-and-protein selectors.
use super::{Build, Fields, GeneSymbol, ProteinQuery, VariantSearch};

/// Parse two checked tokens. A phrase never guesses a gene or amino-acid spelling.
pub(in crate::query) fn parse_shorthand(value: &str) -> Option<(GeneSymbol, ProteinQuery)> {
    let (gene, protein) = shorthand_words(value)?;
    let protein = protein.parse::<ProteinQuery>().ok()?;
    (!protein.is_synonymous()).then_some((gene.parse().ok()?, protein))
}

fn shorthand_words(value: &str) -> Option<(&str, &str)> {
    if value.len() > crate::VariantInput::MAX_BYTES
        || !value.bytes().all(|b| b.is_ascii_graphic() || b == b' ')
    {
        return None;
    }
    let mut words = value.split_ascii_whitespace();
    let gene = words.next()?;
    let protein = words.next()?;
    words.next().is_none().then_some((gene, protein))
}

impl VariantSearch {
    /// Checked positional shorthand as the two original selector words.
    pub fn shorthand_fields(value: &str) -> Option<(&str, &str)> {
        parse_shorthand(value)?;
        shorthand_words(value)
    }

    pub(in crate::query) fn for_shorthand(
        gene: GeneSymbol,
        protein: ProteinQuery,
        build: Option<Build>,
        limit: u32,
        offset: u32,
    ) -> Option<Self> {
        Self::try_from(Fields {
            gene: Some(gene),
            protein: Some(protein),
            coding: None,
            region: None,
            query: None,
            build,
            source: None,
            review_status: None,
            classification: None,
            condition: None,
            has: None,
            limit,
            offset,
        })
        .ok()
    }

    /// A separate structured search for a raw query that matches the checked protein shorthand.
    pub fn structured_protein_search(&self) -> Option<Self> {
        let (gene, protein) = parse_shorthand(&self.0.query.as_ref()?.0)?;
        Self::for_shorthand(gene, protein, self.build(), self.0.limit, 0)
    }
}
