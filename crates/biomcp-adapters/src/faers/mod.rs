//! Source-native FAERS report discovery and its canonical publisher declaration.
mod detail_map;
mod detail_raw;
mod positions;
pub use positions::{Extras, Positions};

/// Turn a saved openFDA drug event reply to a single-report get
/// (`/drug/event.json?search=safetyreportid:"{id}"&limit=5`) into its BioData report, with no
/// network; the no-match reply gives none. The page must hold exactly the one report it reports,
/// as BioMCP's report get requires, and BioMCP maps the row the same way.
pub fn to_report(reply: &[u8]) -> Result<Option<biodata::FaersReport>, crate::ConvertError> {
    Ok(crate::openfda::rows::<detail_raw::Report>(reply)?
        .into_iter()
        .next()
        .map(|row| {
            // Row positions and extras are BioMCP reply facts beside the record.
            let positions::Report {
                data,
                positions,
                extras,
            } = detail_map::report(row).value;
            let _ = (positions, extras);
            data
        }))
}

fetch! {
use biomcp_fetch::{SourceSpec, Terms};
use biomcp_types::Source;
use std::time::Duration;
/// Publisher policy shared by health, outcomes and request admission.
pub static SPEC: SourceSpec = SourceSpec {
    destinations: biomcp_fetch::Destinations::Primary,
    user_agent: None,
    source: Source::Faers,
    base: "https://api.fda.gov/drug/event.json",
    terms: Terms {
        name: crate::adverse_event_sources::FDA_TERMS.name,
        url: crate::adverse_event_sources::FDA_TERMS.url,
        usage: biomcp_types::Use::Attribution,
    },
    quota: &crate::quotas::OPENFDA,
    key: crate::openfda_key::OPTIONAL,
    deadline: Duration::from_secs(15),
    command_budget: None,
};
mod counts;
mod raw;
mod search;
mod suspect;
pub use counts::{CountPage, reactions};
pub use search::{Page, SearchResult, expression, search};
pub use suspect::CandidateCap;

pub mod detail;

pub mod words;

/// Complete source policy and command declaration.
pub(crate) mod decl;
}
