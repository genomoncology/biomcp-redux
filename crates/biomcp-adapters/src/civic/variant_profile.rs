//! Resolve a CIViC profile name through the source's substring search.
use super::{GENES, variant::failure, variant_raw as raw};
use biodata::Text;
use biomcp_fetch::{BadReply, Input, Leg, Read, Reply, RequestError};
use biomcp_types::Reason;
use serde::Deserialize;

#[derive(Deserialize)]
struct Response {
    data: Data,
    errors: Option<Vec<serde::de::IgnoredAny>>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Data {
    molecular_profiles: raw::Connection<Profile>,
}
#[derive(Deserialize)]
struct Profile {
    id: u64,
    name: String,
}
impl Reply for Response {
    fn check(&self) -> Result<(), BadReply> {
        if self
            .errors
            .as_ref()
            .is_some_and(|errors| !errors.is_empty())
        {
            return Err(BadReply);
        }
        self.data.molecular_profiles.check()
    }
}

/// What a profile name input names in CIViC.
#[derive(Debug)]
pub enum Named {
    /// The profile whose name matches the input.
    Profile(u64),
    /// No profile name matches; these profile names start with the input, at most ten.
    Near(Box<[Text]>),
}
/// The most near-match profile names one reply offers.
const NEAR: usize = 10;

/// Find the profile a name names. Names match after trimming whitespace on both sides and
/// ignoring letter case; a name that matches with its case is preferred (1252). With no match,
/// the profile names that start with the input are offered, never substituted.
pub(super) fn named(leg: &Leg<'_>, name: &Text) -> Result<Named, RequestError> {
    let wanted = name.as_str().to_lowercase();
    let mut near = Vec::new();
    let mut after = None;
    loop {
        let body = serde_json::json!({
            "query": "query($name:String!,$after:String){molecularProfiles(name:$name,first:50,after:$after){totalCount \
                pageInfo{hasNextPage endCursor} nodes{id name}}}",
            "variables": {"name": name, "after": after}
        });
        let reply: Response = leg
            .call(
                &GENES,
                Input::json(&[], &body),
                Read::json().cache_if(&|reply: &Response| {
                    reply.data.molecular_profiles.progresses(after.as_ref())
                }),
            )?
            .value;
        let profiles = reply.data.molecular_profiles;
        if !profiles.progresses(after.as_ref()) {
            return Err(failure(Reason::BadReply));
        }
        let folded = |profile: &Profile| profile.name.trim().to_lowercase();
        let found = profiles
            .nodes
            .iter()
            .find(|profile| profile.name.trim() == name.as_str())
            .or_else(|| {
                profiles
                    .nodes
                    .iter()
                    .find(|profile| folded(profile) == wanted)
            });
        if let Some(profile) = found {
            return if raw::id(profile.id) {
                Ok(Named::Profile(profile.id))
            } else {
                Err(failure(Reason::BadReply))
            };
        }
        near.extend(
            profiles
                .nodes
                .iter()
                .filter(|profile| folded(profile).starts_with(&wanted))
                .filter_map(|profile| Text::new(&profile.name).ok()),
        );
        if !profiles.page_info.has_next_page {
            near.truncate(NEAR);
            return Ok(Named::Near(near.into()));
        }
        after = profiles.page_info.end_cursor;
    }
}
