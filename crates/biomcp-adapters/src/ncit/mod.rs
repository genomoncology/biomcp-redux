//! The NCI Thesaurus, asked through NCI's own EVS service: a drug by any of its names, and the
//! drugs of a target.
#![cfg(feature = "fetch")]
mod batch;
mod class;
pub(crate) mod decl;
mod drug;
mod gene;
mod keyed;
mod listing;
mod marker;
mod names;
mod raw;
mod target;
pub(crate) use batch::radiopharmaceutical;
pub use batch::{DrugName, drug_names_batch, trial_name};
pub use gene::{NamedGene, genes_named};
pub use listing::Listed;
pub use marker::{GeneTie, Marker, Named, gene_ties, marker_named, names_only, names_tied};
pub use names::drug_named;
pub use target::drugs_of;

use biomcp_fetch::{Arg, Endpoint, Freshness, Input, KeyUse, Leg, Read, RequestError, SourceSpec};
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
// NCI releases a version a month, and names it in every record.
const SEARCH: Endpoint = SPEC.get("/ncit/search").fresh(Freshness::Days(1));
const CONCEPTS: Endpoint = SPEC.get("/ncit").fresh(Freshness::Days(1));
/// Most rows of one search. NCI serves up to 1,000; the longest target measured has 554.
const ROWS: u64 = 1000;

/// One search of concept names, by one of the service's own ways to match.
fn search(
    leg: &Leg<'_>,
    term: &str,
    (kind, include, rows): (&str, &str, u64),
) -> Result<raw::Search, RequestError> {
    leg.call(
        &SEARCH,
        Input::Params(&[
            ("term", Arg::Text(term)),
            ("type", Arg::Text(kind)),
            ("include", Arg::Text(include)),
            ("pageSize", Arg::Num(rows)),
        ]),
        Read::<raw::Search>::json(),
    )
    .map(|reply| reply.value)
}

/// A name's letters and digits, however they are joined: "RMC-9805", "RMC 9805" and "RMC9805"
/// are one code name.
pub(crate) fn joined_name(name: &str) -> String {
    name.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}
