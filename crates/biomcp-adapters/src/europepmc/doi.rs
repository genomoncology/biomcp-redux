//! Exact DOI lookup followed by the checked Europe PMC core record.
use super::{core, query, search_rows};
use crate::Mapped;
use biodata::Doi;
use biomcp_fetch::{Leg, ReplyMetadata, RequestError};
use biomcp_types::{Article, ArticleSort, Source};

/// Read the core record for a source row whose DOI equals the requested identity.
pub fn by_doi(
    leg: &Leg<'_>,
    doi: &Doi,
) -> Result<Option<(Mapped<Article>, ReplyMetadata)>, RequestError> {
    let term = format!("DOI:{}", query::field(&doi.to_string()));
    let raw = search_rows(leg, &term, ArticleSort::Rank)?;
    let truncated = raw.hit_count > raw.result_list.result.len() as u64;
    let bad_reply = || biomcp_fetch::bad_reply(Source::EuropePmc, None);
    for row in raw.result_list.result {
        let row = row.value().ok_or_else(bad_reply)?;
        let found = row.doi.as_ref().and_then(crate::raw::Field::as_ref);
        if found != Some(doi) {
            continue;
        }
        let id = row.local_id().map_err(|_| bad_reply())?;
        let (card, metadata) = if row.source == "PPR" {
            core::core(leg, &id)?
        } else {
            core::article(leg, &row.source, &row.id, None)?
        };
        if card.value.doi.as_ref() != Some(doi) {
            return Err(bad_reply());
        }
        return Ok(Some((card, metadata)));
    }
    if truncated {
        return Err(bad_reply());
    }
    Ok(None)
}
