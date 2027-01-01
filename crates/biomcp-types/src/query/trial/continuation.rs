//! Preserve the registry cursor and the matching mode that produced it.
use super::{Fields, TrialSearch, TrialSource};
use crate::{QueryInvalid, Text};

const OWNED: &str = "biomcp:ctgov-names:";
const BROADER: &str = "biomcp:ctgov-names:v1:";
/// A page of a search that leaves out trials matching a gene only by a place.
const HELD: &str = "biomcp:ctgov-genes:v1:";

impl TrialSearch {
    /// Restart discovery with every filter retained and no registry cursor or position.
    pub fn first_page(&self) -> Self {
        let mut first = self.clone();
        first.0.next_page = None;
        first.0.offset = 0;
        first
    }

    /// Start the same search for another gene.
    pub fn with_gene(&self, gene: crate::GeneInput) -> Self {
        let mut first = self.first_page();
        first.0.gene = Some(gene);
        first
    }

    /// Start the same search with the source's replacement condition ID.
    pub fn with_replacement_condition(&self, id: biodata::Curie) -> Result<Self, QueryInvalid> {
        let mut first = self.first_page();
        first.0.condition_id = Some(id);
        Self::try_from(*first.0)
    }

    /// The same search with its one word of text as a gene, when that is all of the text, it has
    /// the shape of a gene symbol and no gene is asked for.
    pub fn as_gene_search(&self) -> Option<Self> {
        let mut texts = self.query().into_iter().chain(self.keyword());
        let word = texts.next()?.as_str().trim();
        let symbol = word.len() > 2
            && word.starts_with(|c: char| c.is_ascii_uppercase())
            && (word.bytes()).all(|c| c.is_ascii_uppercase() || c.is_ascii_digit());
        if !symbol
            || texts.next().is_some()
            || self.gene().is_some()
            || self.variant().is_some()
            || self.next_page().is_some()
        {
            return None;
        }
        let mut next = self.first_page();
        next.0.gene = Some(word.parse().ok()?);
        next.0.query = None;
        next.0.keyword = Box::default();
        Self::try_from(*next.0).ok()
    }

    /// Whether the search goes out as it does now: without the trials that match a gene only by a
    /// place, and with a text that holds an OR in brackets beside a gene or variant. A page token
    /// from a version before that goes on with the list it belongs to (1715).
    pub fn current_form(&self) -> bool {
        self.next_page()
            .is_none_or(|token| token.as_str().starts_with(HELD))
    }

    /// A broader registry name search produced this continuation.
    pub fn broader_names(&self) -> bool {
        self.next_page()
            .is_some_and(|token| after(token.as_str(), HELD).starts_with(BROADER))
    }

    /// Registry token alone; the private matching marks never reach the provider.
    pub fn registry_page_token(&self) -> Option<&str> {
        self.next_page()
            .map(|token| after(after(token.as_str(), HELD), BROADER))
    }

    /// Wrap only a broader continuation; exact native tokens remain unchanged.
    pub fn broader_page_token(token: &Text) -> Result<Text, biodata::Error> {
        Text::new(&format!("{BROADER}{token}"))
    }

    /// Wrap a continuation of a search that holds genes to what a trial says.
    pub fn held_page_token(token: &Text) -> Result<Text, biodata::Error> {
        Text::new(&format!("{HELD}{token}"))
    }
}

fn after<'a>(token: &'a str, mark: &str) -> &'a str {
    token.strip_prefix(mark).unwrap_or(token)
}

pub(super) fn validate(fields: &Fields) -> Result<(), QueryInvalid> {
    let Some(token) = fields.next_page.as_ref() else {
        return Ok(());
    };
    let held = token.as_str().starts_with(HELD);
    let token = after(token.as_str(), HELD);
    let broader = token.starts_with(OWNED);
    if !held && !broader {
        return Ok(());
    }
    let native = after(token, BROADER);
    if native.starts_with(OWNED)
        || !Text::new(native).is_ok_and(|value| value.as_str() == native)
        || fields.source != TrialSource::Ctgov
        || (broader && fields.sponsor.is_none() && fields.facility.is_none())
        || (held && fields.gene.is_none() && fields.variant.is_none())
    {
        return Err(QueryInvalid::new(&["next_page"]));
    }
    Ok(())
}
