use super::{
    ArticleSearch, ArticleSource, Fields, GeneInput, RetractionFilter, Text, limit, sort, sources,
};

impl ArticleSearch {
    /// Start a PubMed search for one source-stated gene.
    pub fn for_gene(gene: GeneInput) -> Self {
        Self::for_term(Some(gene), None)
    }
    /// Start a LitSense search with the caller's original text.
    pub fn for_sentence(text: Text) -> Self {
        Self::for_term(None, Some(text)).with_source(ArticleSource::Litsense)
    }
    fn for_term(gene: Option<GeneInput>, text: Option<Text>) -> Self {
        Self(Fields {
            gene,
            text,
            variant: None,
            disease: None,
            drug: None,
            author: None,
            journal: None,
            affiliation: None,
            since: None,
            until: None,
            kind: None,
            source: sources(),
            sort: sort(),
            limit: limit(),
            offset: 0,
            pool: None,
            open_access: false,
            exact_term: false,
            no_preprints: false,
            no_access_lookup: false,
            license_lookup: false,
            retracted: RetractionFilter::default(),
        })
    }
}
