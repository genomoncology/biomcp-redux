//! Public conversions from a saved source reply to its BioData record.
//!
//! Each source family that BioMCP maps onto BioData has one function here, such as
//! [`crate::ctgov::to_trial`]. They read only the bytes given, with no network, no BioMCP reply
//! types and no BioMCP settings, and BioMCP's own adapters run the same mapping before they wrap
//! the record in a reply. Fields a source sends malformed are left out of the record, as in
//! BioMCP's replies.
use biomcp_decode::BadReply;
use std::fmt;

/// Why a saved reply did not convert.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConvertError {
    /// The bytes are not a reply in this source's format.
    Decode,
    /// The reply decoded but lacks the identity or fields its record requires.
    Record,
}
impl fmt::Display for ConvertError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Decode => "the reply is not in this source's format",
            Self::Record => "the reply lacks the identity or fields its record requires",
        })
    }
}
impl std::error::Error for ConvertError {}
impl From<BadReply> for ConvertError {
    fn from(_: BadReply) -> Self {
        Self::Record
    }
}

/// Decode a JSON reply body into a source's native shape.
pub(crate) fn json<T: serde::de::DeserializeOwned>(reply: &[u8]) -> Result<T, ConvertError> {
    serde_json::from_slice(reply).map_err(|_| ConvertError::Decode)
}

/// Admit an XML reply body under the same checks as a live XML read.
pub(crate) fn xml(reply: &[u8]) -> Result<&str, ConvertError> {
    let text = std::str::from_utf8(reply).map_err(|_| ConvertError::Decode)?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    biomcp_decode::xml::validate(text).ok_or(ConvertError::Decode)?;
    Ok(text)
}
