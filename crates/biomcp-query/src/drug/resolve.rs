//! Resolve drug names to exact source records.
use crate::Outcome;
use biomcp_types::{Reason, Source};
#[path = "name_pages.rs"]
mod name_pages;
mod named;
pub(super) use named::{
    Rank, applications, carry, get, get_parts, get_with_name_state, lookup_deadline, within,
};

/// Whether MyChem answered every attempted native read with a definite miss.
pub(in crate::drug) fn mychem_not_found(parts: &[Outcome]) -> bool {
    !parts.is_empty()
        && parts.iter().all(|part| {
            part.sources.first().is_some_and(|source| {
                source.source == Source::Mychem && source.reason == Some(Reason::NotFound)
            })
        })
}
