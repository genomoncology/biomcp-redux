//! HGNC identity resolution preserving source ambiguity and withdrawn identity.
mod resolve;
pub(crate) use resolve::{named_genes, named_note, needs_uniprot_lookup, resolve, unchecked_name};

pub(crate) mod get;
mod next;
pub(crate) mod search;

mod sections;
