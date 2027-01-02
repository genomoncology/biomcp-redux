//! Options whose value a source compares with the names and terms it assigns itself.
use crate::{Request, Source};

/// One such option as a search was asked. A search that finds nothing under it has not shown
/// that the source has none: the typed word may be spelled another way there (1754).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SourceWord<'a> {
    /// The option's field name.
    pub option: &'static str,
    /// The typed value.
    pub value: &'a str,
    /// The source whose spelling the option takes.
    pub source: Source,
}

impl<'a> SourceWord<'a> {
    /// The option as asked, when it was given.
    pub(crate) fn asked(
        option: &'static str,
        value: Option<&'a crate::Text>,
        source: Source,
    ) -> Option<Self> {
        Some(Self {
            option,
            value: value?.as_str(),
            source,
        })
    }
}

impl Request {
    /// The asked options that took a source's own spelling. Each search states its own beside
    /// its fields; a command that states none has none.
    pub fn source_words(&self) -> Vec<SourceWord<'_>> {
        match self {
            Self::SearchAdverseEvent(q) => q.source_words(),
            Self::SearchCellLine(q) => q.source_words(),
            Self::SearchDrug(q) => q.source_words(),
            Self::SearchGrant(q) => q.source_words(),
            Self::SearchGwas(q) => q.source_words(),
            Self::SearchVariant(q) => q.source_words(),
            _ => Vec::new(),
        }
    }
}
