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

// openFDA's received date is year-first. Keep the native text separately when
// the date is incomplete or unparseable.
fn received_date(value: &str) -> Option<biodata::PartialDate> {
    if value.bytes().all(|byte| byte.is_ascii_digit()) && matches!(value.len(), 4 | 6 | 8) {
        crate::source_date::named_date(value.get(..4)?, value.get(4..6), value.get(6..8)).ok()
    } else {
        value.parse().ok()
    }
}

#[cfg(test)]
mod dropped_fields {
    use super::{detail_map, detail_raw};
    use crate::dropped_fields_tests::{check, recorded_body};

    #[test]
    fn recorded_faers_fields() -> Result<(), Box<dyn std::error::Error>> {
        let body = recorded_body(
            include_str!(
                "../../../../tests/replies/adverse-event/faers-recorded-labels/faers/df82d5e9e15361c3ba9b687580b85962fcbf0e69b971da71d3a91813763d7adf.json"
            ),
            "/results/0",
        )?;
        check(
            "faers",
            body,
            include_str!("../../tests/dropped-fields/faers.txt"),
            |body| {
                let raw: detail_raw::Report = serde_json::from_value(body)?;
                let report = detail_map::report(raw);
                serde_json::to_value((
                    report.value.data,
                    report.value.positions,
                    report.value.extras,
                    report.problems,
                    format!("{:?}", report.refusals),
                ))
            },
        )?;
        Ok(())
    }
}
