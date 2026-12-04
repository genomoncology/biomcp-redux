//! Orphadata Science published epidemiology and identifier mappings.
mod mappings;
mod raw;
pub use mappings::to_diseases;
/// Orphadata's file host.
const BASE: &str = "https://www.orphadata.com";
fetch! {
mod bundle;
/// Complete source policy and command declaration.
pub(crate) mod decl;
mod read;
pub(crate) use bundle::{HEALTH_PATH, SCHEDULED, bundle_state};
pub use bundle::{NOTICE, SPEC, sync};
pub(crate) use mappings::SCHEDULED as SCHEDULED_XREFS;
pub use mappings::{card, omim_xrefs};
pub use read::{epidemiology, orpha_code};
}
