//! Exact DOI lookup followed by the checked Europe PMC core record.
use super::{core, query, search_rows};
use crate::Mapped;
use crate::raw::Field;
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
    let mut unreadable_doi = false;
    for row in raw.result_list.result {
        let row = row.value().ok_or_else(bad_reply)?;
        match row.doi.as_ref() {
            Some(Field::Value(found)) if found == doi => {}
            Some(Field::Invalid(_)) => {
                unreadable_doi = true;
                continue;
            }
            _ => continue,
        }
        let id = row.local_id().map_err(|_| bad_reply())?;
        let (card, metadata) = if row.source == "PPR" {
            core::core(leg, &id)?
        } else {
            core::article(leg, &row.source, &row.id, None)?
        };
        if card.value.identity.doi() != Some(doi) {
            return Err(bad_reply());
        }
        return Ok(Some((card, metadata)));
    }
    if truncated || unreadable_doi {
        return Err(bad_reply());
    }
    Ok(None)
}
