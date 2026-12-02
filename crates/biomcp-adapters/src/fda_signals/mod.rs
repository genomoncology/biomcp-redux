//! FDA quarterly safety-signal tables, with a shipped copy for first and offline reads.
mod archive;
pub(crate) mod decl;
mod read;
mod sync;
const SOURCE: biomcp_types::Source = biomcp_types::Source::FdaSafetySignals;
pub use decl::NAME;
pub use decl::SPEC;
pub use read::{Signals, read};
