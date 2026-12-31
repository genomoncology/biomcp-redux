//! Every page of a registry match, read once in large pages of projected fields.
use biodata::{NctId, Text};
use biomcp_fetch::{Arg, BadReply, Input, Leg, Reply, RequestError};
use biomcp_types::{ResolvedSearch, Source, SourceNotice, TrialSearch};
use serde::{Deserialize, de::DeserializeOwned};
use std::collections::{BTreeMap, BTreeSet};

/// Rows per request; the registry served all sites of 1,000 trials in one reply (live 2026-11-17).
const PAGE_SIZE: usize = 1000;

/// One study of a projected page.
pub(super) trait Study: DeserializeOwned {
    fn id(&self) -> NctId;
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", bound = "S: Study")]
struct Page<S> {
    total_count: Option<u64>,
    studies: Option<Vec<S>>,
    next_page_token: Option<Text>,
}
impl<S: Study> Reply for Page<S> {
    fn check(&self) -> Result<(), BadReply> {
        // Only an explicit zero total may leave out the study list.
        let studies = self.studies.as_deref().unwrap_or_default();
        if (self.studies.is_none() && self.total_count != Some(0)) || studies.len() > PAGE_SIZE {
            return Err(BadReply);
        }
        Ok(())
    }
}

/// What the registry's pages held, up to the first later page that failed.
pub(super) struct Pages<T> {
    /// What the caller gathered from the studies.
    pub(super) found: T,
    /// The registry's total for the search.
    pub(super) matched: u64,
    /// The trials read.
    pub(super) read: u64,
    /// The failure of a page after the first. The registry had accepted the search by then, so
    /// this is never a refusal of the search itself.
    pub(super) unread: Option<RequestError>,
}

/// Gather from every matched trial, with the registry's broader name search after an exact zero
/// and the current ID after an obsolete one, as the list of trials does.
pub(super) fn gather<S: Study, T: Default>(
    leg: &Leg<'_>,
    query: &ResolvedSearch<TrialSearch>,
    (gene, conditions, fields): (Option<&str>, &[Text], &str),
    add: impl Fn(&mut T, S),
) -> (Result<Pages<T>, RequestError>, Vec<SourceNotice>) {
    let mut notices = Vec::new();
    let mut search = |id| {
        let mut params = super::search_query::resolved_parameters(query, gene, conditions, id);
        params.insert("fields".into(), fields.into());
        params.insert("pageSize".into(), PAGE_SIZE.to_string());
        let found = read_pages(leg, params.clone(), &add)?;
        // Only a successful exact zero permits the registry's broader name search.
        if !super::search_query::broadens_names(query, Some(found.matched)) {
            return Ok(found);
        }
        let mut broader = params.clone();
        super::filters::name_parameters(query, true, &mut broader);
        let advanced = super::filters::advanced(query, gene, true, id, None);
        if advanced.is_empty() {
            broader.remove("filter.advanced");
        } else {
            broader.insert("filter.advanced".into(), advanced);
        }
        notices.push(super::search_query::guidance(format!(
            "ClinicalTrials.gov exact phrase request {params:?} returned zero trials. \
             BioMCP tried the registry's broader name request {broader:?} once."
        )));
        read_pages(leg, broader, &add)
    };
    let id = query.id().copied();
    let mut result = search(id);
    if let Some(id) = id
        && result.as_ref().is_ok_and(|found| found.matched == 0)
    {
        match super::alias::resolve(leg, id) {
            Ok(Some(canonical)) => {
                result = search(Some(canonical));
                if result.is_ok() {
                    notices.push(super::alias_notice(id, canonical));
                }
            }
            Ok(None) => {}
            Err(error) => result = Err(error),
        }
    }
    (result, notices)
}

/// Read page by page. Only the first page can refuse the search. A part that can't state how many
/// trials it leaves out is a bad reply, not an answer.
pub(super) fn read_pages<S: Study, T: Default>(
    leg: &Leg<'_>,
    mut params: BTreeMap<String, String>,
    mut add: impl FnMut(&mut T, S),
) -> Result<Pages<T>, RequestError> {
    let mut found = T::default();
    let mut matched = None;
    let mut seen_trials = BTreeSet::new();
    let mut seen_tokens = BTreeSet::new();
    let mut unread = None;
    loop {
        let page = match fetch::<S>(leg, &params) {
            Ok(page) => page,
            Err(error) if !seen_tokens.is_empty() => {
                unread = Some(error);
                break;
            }
            Err(error) => return Err(error),
        };
        if let Some(total) = page.total_count {
            if matched.is_some_and(|earlier| earlier != total) {
                return Err(bad_page());
            }
            matched = Some(total);
        }
        for study in page.studies.unwrap_or_default() {
            if !seen_trials.insert(study.id()) {
                return Err(bad_page());
            }
            add(&mut found, study);
        }
        // The registry can offer one more page after the last trial; it is empty.
        let Some(token) = page
            .next_page_token
            .filter(|_| matched != Some(seen_trials.len() as u64))
        else {
            break;
        };
        if !seen_tokens.insert(token.as_str().to_owned()) {
            return Err(bad_page());
        }
        params.insert("pageToken".into(), token.as_str().into());
    }
    let read = seen_trials.len() as u64;
    let matched = matched
        .filter(|&total| total == read || (unread.is_some() && total > read))
        .ok_or_else(bad_page)?;
    // A failed page after an empty match contradicts it, and zero is never a part.
    if unread.is_some() && read == 0 {
        return Err(bad_page());
    }
    Ok(Pages {
        found,
        matched,
        read,
        unread,
    })
}

fn bad_page() -> RequestError {
    biomcp_fetch::bad_reply(Source::ClinicalTrialsGov, Some(200))
}

fn fetch<S: Study>(
    leg: &Leg<'_>,
    params: &BTreeMap<String, String>,
) -> Result<Page<S>, RequestError> {
    let args: Vec<_> = params
        .iter()
        .map(|(k, v)| (k.as_str(), Arg::Text(v)))
        .collect();
    leg.call(
        &super::SEARCH,
        Input::Params(&args),
        biomcp_fetch::Read::<Page<S>>::json(),
    )
    .map(|received| received.value)
}
