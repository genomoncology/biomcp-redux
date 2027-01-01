//! The gene names of the NCI Thesaurus, asked through NCI's own EVS service.
#![cfg(feature = "fetch")]
pub(crate) mod decl;
mod gene;
mod keyed;
mod raw;
pub use gene::{NamedGene, genes_named};

use biomcp_fetch::{KeyUse, SourceSpec};
use biomcp_types::Source;
use std::time::Duration;

/// NCI Thesaurus source declaration.
pub static SPEC: SourceSpec = SourceSpec {
    destinations: biomcp_fetch::Destinations::Primary,
    user_agent: None,
    source: Source::Ncit,
    base: "https://api-evsrest.nci.nih.gov/api/v1/concept",
    terms: crate::disease_sources::components::NCIT,
    quota: &crate::quotas::NCIT,
    key: KeyUse::None,
    deadline: Duration::from_secs(30),
    command_budget: Some(Duration::from_secs(45)),
};
