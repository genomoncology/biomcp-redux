//! Orphadata Science published epidemiology and identifier mappings.
mod bundle;
pub(crate) const SCHEDULED: &[&dyn biomcp_fetch::ScheduledBundle] = bundle::SCHEDULED;
/// Complete source policy and command declaration.
pub(crate) mod decl;
mod mappings;
pub(crate) const SCHEDULED_XREFS: &[&dyn biomcp_fetch::ScheduledBundle] = mappings::SCHEDULED;
mod raw;
mod read;
pub(crate) use bundle::{HEALTH_PATH, bundle_state};
pub use bundle::{NOTICE, SPEC, sync};
pub use mappings::{card, omim_xrefs};
pub use read::{epidemiology, orpha_code};
