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
    /// No single profile name matches; at most ten names to choose among, and how many there were.
    Near {
        /// Profile names in source order, at most ten.
        names: Box<[Box<str>]>,
        /// Every name the reply could have offered, so a cut list says so.
        total: u64,
    },
}
/// The most near-match profile names one reply offers.
const NEAR: usize = 10;

/// Profile names gathered across the source's pages, best match first.
#[derive(Default)]
struct Matches {
    /// Names equal to the input after trimming the source name.
    trimmed: Vec<(u64, Box<str>)>,
    /// Names equal to the input after trimming and ignoring letter case.
    folded: Vec<(u64, Box<str>)>,
    /// Names that start with the input, ignoring letter case.
    near: Vec<Box<str>>,
}
impl Matches {
    /// Read one page; `Some` is a profile whose name is exactly the input, which no later page
    /// can better.
    fn page(&mut self, name: &str, nodes: &[Profile]) -> Option<u64> {
        let wanted = name.to_lowercase();
        for profile in nodes {
            if profile.name == name {
                return Some(profile.id);
            }
            let folded = profile.name.trim().to_lowercase();
            let entry = (profile.id, profile.name.as_str().into());
            if profile.name.trim() == name {
                self.trimmed.push(entry);
            } else if folded == wanted {
                self.folded.push(entry);
            } else if folded.starts_with(&wanted) {
                self.near.push(entry.1);
            }
        }
        None
    }
    /// The one best match, or the names to choose among when none or several tie.
    fn finish(self) -> Named {
        let tied = if self.trimmed.is_empty() {
            self.folded
        } else {
            self.trimmed
        };
        let mut names = match tied.as_slice() {
            [(id, _)] => return Named::Profile(*id),
            [] => self.near,
            _ => tied.into_iter().map(|(_, name)| name).collect(),
        };
        let total = names.len() as u64;
        names.truncate(NEAR);
        Named::Near {
            names: names.into(),
            total,
        }
    }
}

/// Find the profile a name names. A name that equals the input wins; otherwise names match
/// after trimming whitespace on both sides, then also ignoring letter case (1252). With no
/// single match, the profile names that start with the input, or the tied names, are offered,
/// never substituted.
pub(super) fn named(leg: &Leg<'_>, name: &Text) -> Result<Named, RequestError> {
    let mut matches = Matches::default();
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
        if let Some(id) = matches.page(name.as_str(), &profiles.nodes) {
            return checked(id);
        }
        if !profiles.page_info.has_next_page {
            return match matches.finish() {
                Named::Profile(id) => checked(id),
                near => Ok(near),
            };
        }
        after = profiles.page_info.end_cursor;
    }
}
fn checked(id: u64) -> Result<Named, RequestError> {
    if raw::id(id) {
        Ok(Named::Profile(id))
    } else {
        Err(failure(Reason::BadReply))
    }
}

#[cfg(test)]
mod tests {
    use super::{Matches, Named, Profile};

    fn page(names: &[(u64, &str)]) -> Vec<Profile> {
        names
            .iter()
            .map(|(id, name)| Profile {
                id: *id,
                name: (*name).into(),
            })
            .collect()
    }

    #[test]
    fn an_exact_name_on_a_later_page_beats_a_case_or_space_match_on_an_earlier_one() {
        let mut matches = Matches::default();
        assert_eq!(
            matches.page("BCOR ITD", &page(&[(1, "bcor itd"), (2, "BCOR ITD ")])),
            None
        );
        assert_eq!(matches.page("BCOR ITD", &page(&[(3, "BCOR ITD")])), Some(3));
    }

    #[test]
    fn a_same_case_match_beats_a_case_match_and_several_ties_are_offered() {
        let mut matches = Matches::default();
        matches.page("BCOR ITD", &page(&[(1, "bcor itd"), (2, "BCOR ITD ")]));
        assert!(matches!(matches.finish(), Named::Profile(2)));
        let mut matches = Matches::default();
        matches.page("bcor itd", &page(&[(1, "BCOR itd"), (2, "BCOR ITD ")]));
        assert!(matches!(
            matches.finish(),
            Named::Near { names, total: 2 }
                if names.iter().map(|name| &**name).eq(["BCOR itd", "BCOR ITD "])
        ));
    }
}
