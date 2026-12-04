//! Project paper metadata and native identifiers into article rows.
use super::Paper;
use crate::mapped::Problems;
use biodata::ArticleCitation as ArticleHeader;
use biomcp_types::{ArticleItem, ArticleKey};

impl Paper {
    /// Whether a supplied identifier used for citation matching was malformed.
    pub fn unreadable_citation_identity(&self, check_pmid: bool, check_doi: bool) -> bool {
        self.problems
            .iter()
            .any(|problem| match problem.field.as_ref() {
                "external_ids" => true,
                "pmid" => check_pmid,
                "doi" => check_doi,
                _ => false,
            })
    }

    /// Map identifiers and source metadata without joining another provider.
    pub fn item(self, problems: &mut Vec<biomcp_types::Problem>) -> ArticleItem {
        problems.extend(self.problems);
        let record = self.paper_id.as_ref().and_then(crate::mapped::record);
        let mut p = Problems {
            source: biomcp_types::Source::SemanticScholar,
            record: record.clone(),
            list: Vec::new(),
        };
        let date = self.publication_date.or_else(|| {
            self.year
                .and_then(|v| p.optional("date", Some(v.to_string().parse())))
        });
        problems.extend(p.list);
        let ids = self.external_ids;
        let pmid = ids.as_ref().and_then(|v| v.pubmed);
        let pmcid = ids.as_ref().and_then(|v| v.pmc);
        let doi = ids.and_then(|v| v.doi);
        let key = if let Some(id) = pmid {
            Some(ArticleKey::Pubmed(id))
        } else if let Some(id) = pmcid {
            Some(ArticleKey::Pmc(id))
        } else if let Some(id) = doi.clone() {
            Some(ArticleKey::Doi(id))
        } else {
            self.paper_id.map(ArticleKey::SemanticScholar)
        };
        let header = self.title.map(|title| ArticleHeader {
            pmid,
            pmcid,
            doi,
            europepmc_id: None,
            title: Some(title.into()),
            journal: crate::mapped::field_text(
                problems,
                biomcp_types::Source::SemanticScholar,
                record,
                "venue",
                self.venue
                    .filter(|v| !v.is_empty())
                    .map(crate::raw::Field::Value),
            ),
            electronic_date: None,
            date,
            types: Box::default(),
            types_unknown: true,
            first_author: self
                .authors
                .as_ref()
                .and_then(|a| a.first())
                .and_then(|a| a.name.clone()),
            first_author_id: self
                .authors
                .as_ref()
                .and_then(|a| a.first())
                .and_then(|a| a.id.clone()),
            author_count: self.authors.as_ref().map_or(0, |a| a.len() as u32),
        });
        ArticleItem {
            text_withheld: None,
            context_license: None,
            key,
            pmid,
            header,
            cited_by: None,
            open_access: None,
            open_access_source: None,
            open_access_not_checked: false,
            license_not_checked: false,
            license: None,
            sentence: None,
            intents: None,
            influential: None,
            contexts: None,
            found_by: Default::default(),
        }
    }
}
