//! Check current set IDs and versions without retrieving a second copy of the label.
use biodata::{DrugId, Text};
use biomcp_fetch::{Arg, BadReply, Freshness, Input, Leg, Read, Reply, RequestError, SourceSpec};
use serde::Deserialize;

/// Credential-free NLM lookup used to verify an openFDA label recovered from text.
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

const CURRENT: biomcp_fetch::Endpoint = SPEC
    .get("/dailymed/services/v2/spls.json")
    .fresh(Freshness::Days(1))
    .bytes(128 * 1024);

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
/// The set and version published in DailyMed's current label listing.
#[derive(Debug, Deserialize)]
pub struct CurrentLabel {
    setid: DrugId,
    spl_version: u32,
}
impl CurrentLabel {
    /// Verify both the set and the revision, since openFDA's revision can lag DailyMed.
    pub fn matches(&self, id: &DrugId, version: Option<&Text>) -> bool {
        self.setid == *id
            && version.is_some_and(|v| {
                v.as_str()
                    .parse::<u32>()
                    .is_ok_and(|number| number == self.spl_version)
            })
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

/// Fetch one bounded page. A partial listing cannot establish absence.
pub fn current(leg: &Leg<'_>, brand: &Text) -> Result<Vec<CurrentLabel>, RequestError> {
    let args = [("drug_name", Arg::Text(brand.as_str()))];
    let response = leg.call(&CURRENT, Input::Params(&args), Read::<Listing>::json())?;
    Ok(response.value.data)
}
