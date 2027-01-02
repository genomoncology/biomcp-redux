//! HGNC identity resolution preserving source ambiguity and withdrawn identity.
mod name_rule;
mod resolve;
mod spelling;
pub(crate) use name_rule::{
    Gap, GeneName, Listing, NameUse, NamedGene, Unlisted, ask_ncit, found, gene_name, ncit_leg,
    other_sources, protein_note, run_listed, run_named, run_named_for,
};
pub(crate) use resolve::{
    also_named, also_note, lookup_name, named_genes, named_note, needs_uniprot_lookup, one_by, resolve,
    unmarked_genes,
};
pub(crate) use spelling::{Doubt, doubted, offer_others};

pub(crate) mod get;
mod next;
pub(crate) mod number;
pub(crate) mod search;
mod spans;

mod sections;
