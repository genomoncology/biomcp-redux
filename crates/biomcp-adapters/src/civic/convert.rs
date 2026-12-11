//! CIViC's public conversion: a saved molecular-profile reply to BioData profiles.
use super::{member_raw::ProfileFields, variant_subject};
use crate::{ConvertError, mapped::Problems, raw::Field};
use biomcp_types::Source;
use serde::Deserialize;

#[derive(Deserialize)]
struct Reply {
    data: Data,
    errors: Option<Vec<serde::de::IgnoredAny>>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Data {
    molecular_profiles: Nodes,
}
#[derive(Deserialize)]
struct Nodes {
    nodes: Vec<serde_json::Value>,
}
#[derive(Deserialize)]
struct Id {
    id: Option<Field<u64>>,
}

/// Turn a saved CIViC GraphQL `molecularProfiles` reply into the BioData profiles it states, each
/// with every member variant, with no network. BioMCP's variant section builds the same profiles
/// from the same reply. A profile without a valid identifier is left out; a reply that reports
/// GraphQL errors states none.
pub fn to_profiles(reply: &[u8]) -> Result<Vec<biodata::CivicProfile>, ConvertError> {
    let reply: Reply = crate::convert::json(reply)?;
    if reply.errors.is_some_and(|errors| !errors.is_empty()) {
        return Err(ConvertError::Record);
    }
    let mut cx = Problems {
        source: Source::Civic,
        record: None,
        list: Vec::new(),
    };
    let mut refusals = crate::Refusal::None;
    let mut profiles = Vec::new();
    for node in reply.data.molecular_profiles.nodes {
        let id: Id = serde_json::from_value(node.clone()).map_err(|_| ConvertError::Decode)?;
        let own: ProfileFields = serde_json::from_value(node).map_err(|_| ConvertError::Decode)?;
        cx.record = None;
        let Some(id) = variant_subject::identity(id.id, "id", &mut cx) else {
            continue;
        };
        cx.record = crate::mapped::record(id);
        if let Some((profile, _, _)) =
            variant_subject::profile(id, own, None, &mut cx, &mut refusals)
        {
            profiles.push(profile);
        }
    }
    Ok(profiles)
}
