//! Check current set IDs and versions and read DailyMed SPL labels when openFDA lacks them.
mod history;
mod loinc;
mod packaging;
mod spl;
mod spl_parse;
mod spl_text;
mod zip;
use biodata::{DrugId, PartialDate, Text};
use biomcp_fetch::{Arg, BadReply, Freshness, Input, Leg, Read, Reply, RequestError, SourceSpec};
pub use history::{HistoryVersion, history, history_label};
pub use packaging::{packaged_by, product_names};
use serde::Deserialize;
pub use spl::{SplLabel, SplProduct, products, spl};
pub use zip::spl_version;

/// Credential-free NLM lookup for a current Structured Product Label.
pub static SPEC: SourceSpec = SourceSpec {
    destinations: biomcp_fetch::Destinations::Primary,
    user_agent: None,
    source: biomcp_types::Source::OpenfdaLabel,
    terms: biomcp_fetch::Terms {
        name: "DailyMed REST web services",
        url: "https://dailymed.nlm.nih.gov/dailymed/app-support-web-services.cfm",
        usage: biomcp_types::Use::Open,
    },
    base: "https://dailymed.nlm.nih.gov",
    key: biomcp_fetch::KeyUse::None,
    quota: &crate::quotas::DAILYMED,
    deadline: std::time::Duration::from_secs(4),
    command_budget: None,
};

/// Credential-free NLM Structured Product Label XML document read.
pub static LABEL_SPEC: SourceSpec = SourceSpec {
    destinations: biomcp_fetch::Destinations::Primary,
    user_agent: None,
    source: biomcp_types::Source::Dailymed,
    terms: biomcp_fetch::Terms {
        name: "DailyMed REST web services",
        url: "https://dailymed.nlm.nih.gov/dailymed/app-support-web-services.cfm",
        usage: biomcp_types::Use::Open,
    },
    base: "https://dailymed.nlm.nih.gov",
    key: biomcp_fetch::KeyUse::None,
    quota: &crate::quotas::DAILYMED,
    deadline: std::time::Duration::from_secs(15),
    command_budget: None,
};

/// Source declaration for DailyMed SPL labels read when openFDA lacks them.
pub(crate) static DECL: crate::decl::SourceDecl = crate::decl::SourceDecl {
    spec: &crate::dailymed::LABEL_SPEC,
    display: "DailyMed",
    discovery_aliases: &["DailyMed"],
    registry_order: None,
    probe: crate::decl::Probe::Get(
        "/dailymed/services/v2/spls.json",
        &[("pagesize", Arg::Num(1))],
    ),
    components: &[],
    auxiliary: &[],
    bundles: &[],
    guidance: crate::decl::Guidance {
        deadline: None,
        quota: None,
    },
    key: None,
};

/// 100 sets with long titles, as of cat or milk, take up to 171 KB (January 2, 2027).
const MOST_LISTED: u64 = 1024 * 1024;

const CURRENT: biomcp_fetch::Endpoint = SPEC
    .get("/dailymed/services/v2/spls.json")
    .fresh(Freshness::Days(1))
    .bytes(MOST_LISTED);

const CURRENT_LABEL: biomcp_fetch::Endpoint = LABEL_SPEC
    .get("/dailymed/services/v2/spls.json")
    .fresh(Freshness::Days(1))
    .bytes(MOST_LISTED);

/// A publisher filter for the current DailyMed SPL catalog.
#[derive(Clone, Copy, Debug)]
pub enum Filter<'a> {
    /// The publisher's brand or generic name lookup.
    Name(&'a Text),
    /// The exact FDA application number.
    Application(&'a DrugId),
    /// The exact SPL set ID.
    Set(&'a DrugId),
}

#[derive(Debug, Deserialize)]
struct Listing {
    data: Vec<CurrentLabel>,
    metadata: Metadata,
}
#[derive(Debug, Deserialize)]
struct Metadata {
    total_elements: usize,
    current_page: usize,
}
/// A set in DailyMed's current label listing, read only through these methods to compare it
/// with an openFDA label.
#[derive(Clone, Debug, Deserialize)]
#[serde(transparent)]
pub struct CurrentLabel(LabelRow);
/// The listing row's fields, private to this adapter.
#[derive(Clone, Debug, Deserialize)]
struct LabelRow {
    /// The SPL set shared with openFDA.
    setid: DrugId,
    /// The version DailyMed currently lists.
    spl_version: u32,
    /// The publisher's full title, which typically starts with the brand and ingredient.
    #[serde(deserialize_with = "crate::native_text::deserialize")]
    title: Text,
    /// The publication date DailyMed lists for this revision, when present.
    published_date: Option<PublishedDate>,
}

#[derive(Clone, Debug)]
struct PublishedDate(PartialDate);

impl<'de> Deserialize<'de> for PublishedDate {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = Text::deserialize(deserializer)?;
        history::parse_published_date(raw.as_str())
            .map(Self)
            .map_err(serde::de::Error::custom)
    }
}
impl CurrentLabel {
    /// The SPL set shared with openFDA.
    pub fn setid(&self) -> &DrugId {
        &self.0.setid
    }
    /// The version DailyMed currently lists.
    pub fn spl_version(&self) -> u32 {
        self.0.spl_version
    }
    /// The publisher's full title, which typically starts with the brand and ingredient.
    pub fn title(&self) -> &Text {
        &self.0.title
    }
    /// The publication date DailyMed lists for this revision, when stated.
    pub fn published_date(&self) -> Option<PartialDate> {
        self.0.published_date.as_ref().map(|date| date.0)
    }
}
impl Reply for Listing {
    fn check(&self) -> Result<(), BadReply> {
        if self.metadata.current_page == 1 && self.metadata.total_elements >= self.data.len() {
            Ok(())
        } else {
            Err(BadReply)
        }
    }
}

/// Fetch one bounded page. A truncated listing cannot establish which label to choose.
pub fn current(
    leg: &Leg<'_>,
    filter: Filter<'_>,
) -> Result<Option<Vec<CurrentLabel>>, RequestError> {
    let (rows, total) = page(leg, filter)?;
    Ok((total == rows.len()).then_some(rows))
}

/// The first page of a listing, and how many sets DailyMed says the whole listing has.
pub fn page(
    leg: &Leg<'_>,
    filter: Filter<'_>,
) -> Result<(Vec<CurrentLabel>, usize), RequestError> {
    let endpoint = if leg.spec().source == LABEL_SPEC.source {
        &CURRENT_LABEL
    } else {
        &CURRENT
    };
    let native;
    let (key, value) = match filter {
        Filter::Name(name) => ("drug_name", name.as_str()),
        Filter::Application(id) => {
            native = id.to_string();
            ("application_number", native.as_str())
        }
        Filter::Set(id) => {
            native = id.to_string();
            ("setid", native.as_str())
        }
    };
    let args = [(key, Arg::Text(value))];
    let response = leg.call(endpoint, Input::Params(&args), Read::<Listing>::json())?;
    let listing = response.value;
    if let Filter::Set(id) = filter
        && (listing.metadata.total_elements > 1
            || listing.data.iter().any(|row| row.0.setid != *id))
    {
        return Err(biomcp_fetch::bad_reply(leg.spec().source, Some(200)));
    }
    Ok((listing.data, listing.metadata.total_elements))
}

/// The form in which two product names are compared: letters and digits alone, in lower case.
pub fn name_key(name: &str) -> String {
    name.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}
