//! Network-free checks for decoding saved source replies.
//!
//! BioMCP's fetch layer and its public source conversions share these, so a saved reply is
//! checked the same way whether it came over the network or from a file.
use std::fmt;

/// A rejected decoded reply; carries no provider text.
#[derive(Clone, Copy, Debug)]
pub struct BadReply;
impl fmt::Display for BadReply {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("fetch.bad_reply")
    }
}
impl std::error::Error for BadReply {}

/// Bounded XML documents and ordered inline text.
pub mod xml;
