//! FDA communication records and available page text for searches without a full crawl.
//! `scripts/fda_dsc_seed.py` rebuilds the seed with the FDA adapter, 30 seconds between reads.
use biodata::{DrugSafetyCommunicationText, PartialDate};
use biomcp_types::DrugSafetyCommunication;
use serde::Deserialize;

/// The search record and the page text available to match, held outside the reply.
#[derive(Debug, Clone)]
pub struct SearchRow {
    /// FDA's index and page facts.
    pub header: DrugSafetyCommunication,
    /// The page's visible text once the page is read: `None` while it is unread, and `Some(None)`
    /// when the read page shows no text, which still counts as searched.
    pub text: Option<Option<DrugSafetyCommunicationText>>,
}

/// A read page's visible text as FDA's text value; a page with no visible text holds none.
pub(super) fn page_text(text: &str) -> Option<DrugSafetyCommunicationText> {
    crate::native_text::admit(text).ok().map(Into::into)
}

#[derive(Deserialize)]
struct SeedRow {
    #[serde(flatten)]
    header: DrugSafetyCommunication,
    text: Option<Vec<String>>,
}

#[derive(Debug)]
pub(super) struct Seed {
    /// The day the seed was read from FDA.
    pub date: PartialDate,
    /// Each communication's row, its page read.
    pub items: Vec<SearchRow>,
}

/// The shipped seed, parsed on each use: about 50 rows.
pub(super) fn seed() -> Result<Seed, serde_json::Error> {
    #[derive(Deserialize)]
    struct StoredSeed {
        date: PartialDate,
        items: Vec<SeedRow>,
    }
    let StoredSeed { date, items } = serde_json::from_str(include_str!("seed.json"))?;
    let items = items
        .into_iter()
        .map(|row| SearchRow {
            header: row.header,
            text: row
                .text
                .filter(|lines| !lines.is_empty())
                .map(|lines| page_text(&lines.join(" "))),
        })
        .collect();
    Ok(Seed { date, items })
}
