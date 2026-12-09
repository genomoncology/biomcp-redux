//! A command that would send a drug search's typed name unresolved fails the ratchet (1420, 1426).
use super::{Check, proof_support::rejects};

#[test]
fn a_search_sent_as_typed_outside_the_resolver_is_rejected() -> Check {
    rejects(
        "crates/biomcp-query/src/trial/drug_names.rs",
        "fn send(query: TrialSearch) -> ResolvedSearch<TrialSearch> { ResolvedSearch::as_typed(query) }",
        "only the drug resolver sends a search as typed",
    )
}

#[test]
fn a_search_name_stated_outside_the_resolver_is_rejected() -> Check {
    rejects(
        "crates/biomcp-query/src/trial/drug_names.rs",
        "fn name(typed: Text) -> SearchName { SearchName::stated(typed) }",
        "only the drug resolver states search names",
    )
}

#[test]
fn a_renamed_resolved_search_is_rejected() -> Check {
    rejects(
        "crates/biomcp-query/src/trial/drug_names.rs",
        "use biomcp_types::ResolvedSearch as Sent;",
        "are not renamed",
    )
}
