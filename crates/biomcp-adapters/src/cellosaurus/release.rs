use super::{Arg, Freshness, Input, Leg, Read, RequestError, SPEC};

/// Independent cacheable release provenance; no database counts become search totals.
pub fn release(
    leg: &Leg<'_>,
) -> Result<crate::Mapped<biodata::SourceRelease>, RequestError> {
    let endpoint = SPEC.get("/release-info").fresh(Freshness::Days(1));
    let reply: super::release_reply::ReleaseReply = leg
        .call(
            &endpoint,
            Input::Params(&[("format", Arg::Text("json"))]),
            Read::json(),
        )?
        .value;
    let mapped = super::release_reply::release(reply);
    let date = mapped.value.updated.map(|date| date.to_string());
    leg.registry_release(date.as_deref(), mapped.value.version.as_ref());
    Ok(mapped)
}
