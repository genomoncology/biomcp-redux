//! A page size that still knows whether the caller gave one. A list of drugs without one fills
//! its page, so a typed ten differs there from the ten that other searches use.
use serde::{Deserialize, Serialize};

/// Rows a page of a search that got no page size.
const UNSTATED: u32 = 10;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct PageLimit(Option<u32>);

impl PageLimit {
    pub(crate) fn of(limit: u32) -> Self {
        Self(Some(limit))
    }
    /// The page size that the caller gave.
    pub(crate) fn stated(self) -> Option<u32> {
        self.0
    }
    /// The page size of a search for rows.
    pub(crate) fn effective(self) -> u32 {
        self.0.unwrap_or(UNSTATED)
    }
}

impl Serialize for PageLimit {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.effective().serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for PageLimit {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        u32::deserialize(d).map(Self::of)
    }
}
