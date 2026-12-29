//! Facilities counted over every page of a registry match, each name exactly as registered.
use biodata::{NctId, Text, TrialLocation};
use biomcp_fetch::{Leg, RequestError};
use biomcp_types::{SourceNotice, TrialSearch, TrialSiteCount, TrialSiteCounts};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

const FIELDS: &str = "NCTId,LocationFacility,LocationCity,LocationCountry";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Study {
    protocol_section: Protocol,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Protocol {
    identification_module: Identification,
    contacts_locations_module: Option<Locations>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Identification {
    nct_id: NctId,
}
#[derive(Deserialize)]
struct Locations {
    locations: Option<Vec<Site>>,
}
#[derive(Deserialize)]
struct Site {
    facility: Option<Box<str>>,
    city: Option<Box<str>>,
    country: Option<Box<str>>,
}
impl super::every_page::Study for Study {
    fn id(&self) -> NctId {
        self.protocol_section.identification_module.nct_id
    }
}
type Key = (Box<str>, Option<Box<str>>, Option<Box<str>>);
/// Each site's trial count.
type Sites = BTreeMap<Key, u64>;
impl Study {
    /// Each named site once per trial, however often the trial lists it.
    fn sites(self) -> BTreeSet<Key> {
        self.protocol_section
            .contacts_locations_module
            .and_then(|module| module.locations)
            .unwrap_or_default()
            .into_iter()
            .filter_map(|site| site.facility.map(|name| (name, site.city, site.country)))
            .collect()
    }
}

/// The sites of the trials read, and why a later page of the match was not.
#[derive(Debug)]
pub struct SiteCounts {
    /// The counts of the pages read.
    pub counts: TrialSiteCounts,
    /// The failure of a page after the first. The registry had accepted the search by then, so
    /// this is never a refusal of the search itself.
    pub unread: Option<RequestError>,
}

/// Count the facilities of every matched trial and keep the `limit` most.
pub fn site_count(
    leg: &Leg<'_>,
    query: &biomcp_types::ResolvedSearch<TrialSearch>,
    gene: Option<&str>,
    conditions: &[Text],
) -> (Result<SiteCounts, RequestError>, Vec<SourceNotice>) {
    let fields = (gene, conditions, FIELDS);
    let (result, notices) =
        super::every_page::gather(leg, query, fields, |sites: &mut Sites, study: Study| {
            for site in study.sites() {
                *sites.entry(site).or_default() += 1;
            }
        });
    let limit = query.limit() as usize;
    (result.map(|pages| most(pages, limit)), notices)
}

fn most(pages: super::every_page::Pages<Sites>, limit: usize) -> SiteCounts {
    let facilities_total = pages.found.len() as u64;
    let mut rows: Vec<_> = pages.found.into_iter().collect();
    // The key order already sorts by name, city and country; a stable sort keeps it within a count.
    rows.sort_by_key(|(_, trials)| std::cmp::Reverse(*trials));
    rows.truncate(limit);
    let counts = TrialSiteCounts {
        trials_matched: pages.matched,
        trials_read: pages.read,
        facilities_total,
        facilities: rows
            .into_iter()
            .map(|((facility, city, country), trials)| TrialSiteCount {
                site: {
                    let mut record = TrialLocation::default();
                    record.facility = Some(facility);
                    record.city = city;
                    record.country = country;

                    record
                },
                trials,
            })
            .collect(),
    };
    SiteCounts {
        counts,
        unread: pages.unread,
    }
}
