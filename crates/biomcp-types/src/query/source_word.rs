//! Options whose value a source compares with the names and terms it assigns itself.
use crate::{Request, Source};

/// How a search that found nothing learns whether the source knows the typed word at all.
/// Each option states its own beside its definition (1754).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WordCheck {
    /// The search was the word alone, so its zero is the source's answer for the word.
    Asked,
    /// One more search, for the word alone.
    Alone(Box<Request>),
    /// The source's reply lists the phrases it doesn't know; this option's end with this tag.
    ReplyNames(&'static str),
    /// The search looked the word up itself: `absent` says that the source doesn't have it.
    LookedUp,
    /// One count of the FAERS reports under this expression.
    Reports(Box<str>),
    /// Nothing can be asked.
    Cannot,
}

impl WordCheck {
    /// The search for the word alone, unless the search asked was already that one.
    pub(crate) fn alone(probe: Option<Request>, already: bool) -> Self {
        match probe {
            _ if already => Self::Asked,
            Some(probe) => Self::Alone(Box::new(probe)),
            None => Self::Cannot,
        }
    }
}

/// One such option as a search was asked. A search that finds nothing under it has not shown
/// that the source has none: the typed word may be spelled another way there (1754).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceWord<'a> {
    /// The option's field name.
    pub option: &'static str,
    /// The typed value.
    pub value: &'a str,
    /// The source whose spelling the option takes.
    pub source: Source,
    /// How to learn whether the source knows the word.
    pub check: WordCheck,
}

impl<'a> SourceWord<'a> {
    /// The option as asked, when it was given.
    pub(crate) fn asked(
        option: &'static str,
        value: Option<&'a crate::Text>,
        source: Source,
        check: impl FnOnce() -> WordCheck,
    ) -> Option<Self> {
        Some(Self {
            option,
            value: value?.as_str(),
            source,
            check: check(),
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
