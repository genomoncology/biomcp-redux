//! Source-native FAERS report discovery and its canonical publisher declaration.
use biomcp_fetch::{SourceSpec, Terms};
use biomcp_types::Source;
use std::time::Duration;
/// Publisher policy shared by health, outcomes and request admission.
pub static SPEC: SourceSpec = SourceSpec {
    destinations: biomcp_fetch::Destinations::Primary,
    user_agent: None,
    source: Source::Faers,
    base: "https://api.fda.gov/drug/event.json",
    terms: Terms {
        name: crate::adverse_event_sources::FDA_TERMS.name,
        url: crate::adverse_event_sources::FDA_TERMS.url,
        usage: biomcp_types::Use::Attribution,
    },
    quota: &crate::quotas::OPENFDA,
    key: crate::openfda_key::OPTIONAL,
    deadline: Duration::from_secs(15),
    command_budget: None,
};
mod counts;
mod raw;
mod search;
mod suspect;
pub use counts::{CountPage, reactions};
pub use search::{Page, expression, search};
pub use suspect::limit_guidance as suspect_limit_guidance;

pub mod detail;
mod detail_map;
mod detail_raw;

mod positions;
pub mod words;
pub use positions::{Extras, Positions};

/// Complete source policy and command declaration.
pub(crate) mod decl;

// openFDA publishes year-first dates and 102 for day precision.
// https://open.fda.gov/fields/drugevent_reference.pdf
fn first_received_date(
    value: &str,
    format: Option<&str>,
) -> Result<biodata::PartialDate, biomcp_fetch::BadReply> {
    use biomcp_fetch::BadReply;
    let compact = value.bytes().all(|byte| byte.is_ascii_digit());
    match format {
        Some("102") if compact && value.len() == 8 => {}
        Some(_) => return Err(BadReply),
        None => {}
    }
    if compact && matches!(value.len(), 4 | 6 | 8) {
        crate::source_date::named_date(
            value.get(..4).ok_or(BadReply)?,
            value.get(4..6),
            value.get(6..8),
        )
    } else {
        value.parse().map_err(|_| BadReply)
    }
}

#[cfg(test)]
pub(crate) fn dropped_field_projection(
    body: serde_json::Value,
) -> serde_json::Result<serde_json::Value> {
    let raw: detail_raw::Report = serde_json::from_value(body)?;
    let report = detail_map::report(raw);
    serde_json::to_value((
        report.value.data,
        report.value.positions,
        report.value.extras,
        report.problems,
        format!("{:?}", report.refusals),
    ))
}
