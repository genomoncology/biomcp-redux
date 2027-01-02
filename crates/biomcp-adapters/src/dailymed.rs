//! Check current set IDs and versions and read DailyMed SPL labels when openFDA lacks them.
pub(crate) mod brand;
mod history;
mod loinc;
mod packaging;
mod spl;
mod spl_parse;
mod spl_text;
mod zip;
use biodata::{DrugId, PartialDate, Text};
use biomcp_fetch::{Arg, BadReply, Freshness, Input, Leg, Read, Reply, RequestError, SourceSpec};
pub use brand::{title_has_only_beginning, title_lists_brand};
pub use history::{HistoryVersion, history, history_label};
pub use packaging::{packaged_by, product_names, set_is};
use serde::Deserialize;
pub use spl::{SplLabel, spl};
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

const CURRENT: biomcp_fetch::Endpoint = SPEC
    .get("/dailymed/services/v2/spls.json")
    .fresh(Freshness::Days(1))
    .bytes(128 * 1024);

const CURRENT_LABEL: biomcp_fetch::Endpoint = LABEL_SPEC
    .get("/dailymed/services/v2/spls.json")
    .fresh(Freshness::Days(1))
    .bytes(128 * 1024);

/// A publisher filter for the current DailyMed SPL catalog.
#[derive(Clone, Copy, Debug)]
pub enum Filter<'a> {
    /// The publisher's brand or generic name lookup.
    Name(&'a Text),
    /// The exact FDA application number.
    Application(&'a DrugId),
    /// The name lookup among generic names alone.
    Generic(&'a Text),
    /// The name lookup among the names of products alone, which leaves out a product that only
    /// holds the name as an ingredient.
    Brand(&'a Text),
    /// The sets of an application in which DailyMed lists a product by this brand or generic name.
    Named(&'a DrugId, &'a Text),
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
#[derive(Debug, Deserialize)]
#[serde(transparent)]
pub struct CurrentLabel(LabelRow);
/// The listing row's fields, private to this adapter.
#[derive(Debug, Deserialize)]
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

#[derive(Debug)]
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

/// Fetch one bounded page under openFDA's auxiliary DailyMed spec. A truncated listing cannot
/// establish which label to choose.
pub fn current(
    leg: &Leg<'_>,
    filter: Filter<'_>,
) -> Result<Option<Vec<CurrentLabel>>, RequestError> {
    current_with(leg, &CURRENT, filter)
}

/// Fetch one bounded page under DailyMed's own source spec.
pub fn current_label(
    leg: &Leg<'_>,
    filter: Filter<'_>,
) -> Result<Option<Vec<CurrentLabel>>, RequestError> {
    current_with(leg, &CURRENT_LABEL, filter)
}

/// The first page of a listing and how many sets DailyMed says the whole listing has, under
/// openFDA's auxiliary spec or DailyMed's own.
pub fn first_page(
    leg: &Leg<'_>,
    filter: Filter<'_>,
    own_spec: bool,
) -> Result<(Vec<CurrentLabel>, usize), RequestError> {
    page_with(leg, if own_spec { &CURRENT_LABEL } else { &CURRENT }, filter)
}

fn current_with(
    leg: &Leg<'_>,
    endpoint: &biomcp_fetch::Endpoint,
    filter: Filter<'_>,
) -> Result<Option<Vec<CurrentLabel>>, RequestError> {
    let (rows, total) = page_with(leg, endpoint, filter)?;
    Ok((total == rows.len()).then_some(rows))
}

fn page_with(
    leg: &Leg<'_>,
    endpoint: &biomcp_fetch::Endpoint,
    filter: Filter<'_>,
) -> Result<(Vec<CurrentLabel>, usize), RequestError> {
    let native = match filter {
        Filter::Application(id) | Filter::Named(id, _) | Filter::Set(id) => id.to_string(),
        Filter::Name(_) | Filter::Generic(_) | Filter::Brand(_) => String::new(),
    };
    let id = Arg::Text(&native);
    let args = match filter {
        Filter::Name(name) => vec![("drug_name", Arg::Text(name.as_str()))],
        Filter::Generic(name) => vec![
            ("drug_name", Arg::Text(name.as_str())),
            ("name_type", Arg::Text("generic")),
        ],
        Filter::Brand(name) => vec![
            ("drug_name", Arg::Text(name.as_str())),
            ("name_type", Arg::Text("brand")),
        ],
        Filter::Application(_) => vec![("application_number", id)],
        Filter::Named(_, name) => vec![
            ("application_number", id),
            ("drug_name", Arg::Text(name.as_str())),
        ],
        Filter::Set(_) => vec![("setid", id)],
    };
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
