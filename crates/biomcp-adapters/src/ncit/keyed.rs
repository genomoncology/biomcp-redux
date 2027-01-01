//! The concepts of one kind that have one of the asked keys, in one SPARQL query.
use super::raw::{Concept, Search};
use biomcp_fetch::{Arg, Endpoint, Freshness, Input, Leg, Read, RequestError};
use std::collections::BTreeSet;

const QUERY: Endpoint = super::SPEC
    .post_text("/ncit/search")
    .idempotent()
    .fresh(Freshness::Days(1));
/// Binds a concept's names to `?k`, in lower case and without hyphens and spaces.
pub(super) const UNMARKED: &str = ":P90 ?s . BIND(REPLACE(LCASE(STR(?s)), \"[ -]\", \"\") AS ?k)";

/// The current concepts of a semantic type whose key, as `key` binds it to `?k`, is one of `keys`.
pub(super) fn keyed(
    leg: &Leg<'_>,
    (semantic, include): (&str, &str),
    key: &str,
    keys: &BTreeSet<String>,
) -> Result<Vec<Concept>, RequestError> {
    let query = format!(
        "SELECT DISTINCT ?code WHERE {{ ?c :P106 \"{semantic}\" ; :NHC0 ?code ; {key} \
         VALUES ?k {{ {} }} }}",
        literals(keys)
    );
    Ok(asked(leg, &query, include)?.0)
}

/// The keys as SPARQL strings. A JSON string is one too.
pub(super) fn literals(keys: &BTreeSet<String>) -> String {
    let keys: Vec<_> = keys
        .iter()
        .map(|key| serde_json::Value::from(key.as_str()).to_string())
        .collect();
    keys.join(" ")
}

/// The current concepts that a query finds, and whether an expired copy answered.
pub(super) fn asked(
    leg: &Leg<'_>,
    query: &str,
    include: &str,
) -> Result<(Vec<Concept>, bool), RequestError> {
    let params = [
        ("include", Arg::Text(include)),
        ("pageSize", Arg::Num(super::ROWS)),
    ];
    let input = Input::Text {
        params: &params,
        body: query,
    };
    let reply = leg.call(&QUERY, input, Read::<Search>::json())?;
    if reply.value.missing() > 0 {
        return Err(biomcp_fetch::bad_reply(biomcp_types::Source::Ncit, None));
    }
    let current = |concept: &Concept| !concept.retired();
    let concepts = reply.value.into_concepts().filter(current).collect();
    Ok((concepts, reply.meta.stale))
}
