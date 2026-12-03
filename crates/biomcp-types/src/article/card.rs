use crate::{Capped, Text, WithheldArticleText};
use serde::{Deserialize, Serialize};

/// Publication content and the result of applying text access terms.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct Article<A = Box<[Text]>> {
    /// Text access notice for this reply.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text_withheld: Option<WithheldArticleText>,
    /// Source publication.
    #[serde(flatten)]
    pub record: biodata::Article<A>,
}

impl<A> std::ops::Deref for Article<A> {
    type Target = biodata::Article<A>;

    fn deref(&self) -> &Self::Target {
        &self.record
    }
}

impl Article {
    /// Disclose the first ten authors and retain the whole count.
    pub fn card(self) -> Article<Capped<Text>> {
        Article {
            text_withheld: self.text_withheld,
            record: self.record.map_authors(|authors| Capped {
                total: authors.len() as u64,
                items: authors.into_iter().take(10).collect(),
            }),
        }
    }
}

/// Citation metadata under the published BioMCP article-header schema.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ArticleHeader(pub biodata::ArticleCitation);

#[cfg(feature = "schema")]
impl schemars::JsonSchema for ArticleHeader {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        biodata::ArticleCitation::schema_name()
    }

    fn schema_id() -> std::borrow::Cow<'static, str> {
        biodata::ArticleCitation::schema_id()
    }

    fn json_schema(generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
        biodata::ArticleCitation::json_schema(generator)
    }
}
