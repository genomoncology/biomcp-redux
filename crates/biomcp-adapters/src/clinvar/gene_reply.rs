//! E-utilities reply shapes for ClinVar gene counts and variation summaries.
use super::search_errors::SearchErrors;
use biomcp_fetch::{Arg, BadReply, Endpoint, Freshness, Input, Leg, Read, Reply, RequestError};
use serde::Deserialize;
use std::collections::BTreeMap;

const SUMMARY: Endpoint = super::SPEC.get("/esummary.fcgi").fresh(Freshness::Days(1));

#[derive(Deserialize)]
pub(super) struct Info {
    pub(super) einforesult: InfoResult,
}
#[derive(Deserialize)]
pub(super) struct InfoResult {
    pub(super) dbinfo: Vec<DbInfo>,
}
#[derive(Deserialize)]
pub(super) struct DbInfo {
    pub(super) dbname: String,
    pub(super) dbbuild: String,
    pub(super) lastupdate: String,
}
impl Reply for Info {
    fn check(&self) -> Result<(), BadReply> {
        match self.einforesult.dbinfo.as_slice() {
            [info]
                if info.dbname == "clinvar"
                    && !info.dbbuild.trim().is_empty()
                    && !info.lastupdate.trim().is_empty() =>
            {
                Ok(())
            }
            _ => Err(BadReply),
        }
    }
}

#[derive(Deserialize)]
pub(super) struct Search {
    pub(super) esearchresult: Found,
}
#[derive(Deserialize)]
pub(super) struct Found {
    pub(super) count: String,
    pub(super) retstart: String,
    pub(super) idlist: Vec<String>,
    #[serde(rename = "ERROR")]
    pub(super) error: Option<serde::de::IgnoredAny>,
    errorlist: Option<SearchErrors>,
}
impl Found {
    pub(super) fn total(&self) -> Result<u64, BadReply> {
        self.count.parse().map_err(|_| BadReply)
    }
    pub(super) fn ids(&self) -> Result<Vec<u64>, BadReply> {
        self.idlist
            .iter()
            .map(|id| id.parse().map_err(|_| BadReply))
            .collect()
    }
}
impl Reply for Search {
    fn check(&self) -> Result<(), BadReply> {
        let found = &self.esearchresult;
        let total = found.total()?;
        if found.error.is_some()
            || found
                .errorlist
                .as_ref()
                .is_some_and(|errors| !errors.allows_result(total, found.idlist.len()))
        {
            return Err(BadReply);
        }
        found.ids()?;
        found.retstart.parse::<u64>().map_err(|_| BadReply)?;
        Ok(())
    }
}

#[derive(Deserialize)]
pub(super) struct Summary<T = SummaryRecord> {
    pub(super) result: SummaryResult<T>,
}
#[derive(Deserialize)]
pub(super) struct SummaryResult<T> {
    pub(super) uids: Vec<String>,
    #[serde(flatten)]
    pub(super) records: BTreeMap<String, T>,
}
#[derive(Deserialize)]
pub(super) struct SummaryRecord {
    pub(super) germline_classification: Germline,
}
#[derive(Deserialize)]
pub(super) struct VariationSummary {
    pub(super) uid: String,
    pub(super) accession: biodata::VcvId,
    pub(super) title: String,
    /// One member per allele; a haplotype or compound record has several. A summary without
    /// it is never read as one allele.
    pub(super) variation_set: Option<Vec<VariationMember>>,
}
#[derive(Deserialize)]
pub(super) struct VariationMember {
    /// Other names submitters gave the allele, such as F508del or factor V Leiden; none when
    /// ClinVar lists no other name.
    pub(super) aliases: Option<Vec<String>>,
}
#[derive(Deserialize)]
pub(super) struct Germline {
    pub(super) review_status: String,
}
impl<T: serde::de::DeserializeOwned> Reply for Summary<T> {
    fn check(&self) -> Result<(), BadReply> {
        let result = &self.result;
        if result.uids.len() != result.records.len()
            || result
                .uids
                .iter()
                .any(|uid| !result.records.contains_key(uid))
        {
            return Err(BadReply);
        }
        Ok(())
    }
}

pub(super) type Summaries = BTreeMap<String, VariationSummary>;

pub(super) fn summaries(leg: &Leg<'_>, ids: &[Box<str>]) -> Result<Summaries, RequestError> {
    if ids.is_empty() {
        return Ok(Summaries::new());
    }
    let reply = leg.call(
        &SUMMARY,
        Input::Params(&[
            ("db", Arg::Text("clinvar")),
            ("id", Arg::Ids(ids)),
            ("retmode", Arg::Text("json")),
            ("tool", Arg::Text("biomcp")),
        ]),
        Read::<Summary<VariationSummary>>::json().check(&|reply| {
            let records = &reply.result.records;
            if records.len() != ids.len()
                || ids.iter().any(|id| {
                    records.get(id.as_ref()).is_none_or(|row| {
                        row.uid != id.as_ref()
                            || row.accession.version().is_some()
                            || row.accession.get().to_string() != id.as_ref()
                    })
                })
            {
                return Err(BadReply);
            }
            Ok(())
        }),
    )?;
    Ok(reply.value.result.records)
}
