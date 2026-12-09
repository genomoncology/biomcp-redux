//! The 1431 review's rules for a failed name read and a combination's reason.
use super::combination::{as_records_name, line_note};
use super::named::unfinished;
use biomcp_types::Reason;

/// A read cut off mid-body is a bad reply, not a deadline, and still settles nothing (1431
/// review); only MyChem's refusal of the query or its definite miss answers for the name.
#[test]
fn only_an_answer_for_the_input_lets_another_source_read_the_brand() {
    for why in [
        Reason::DeadlineExceeded,
        Reason::RateLimited,
        Reason::LocalQuota,
        Reason::Unavailable,
        Reason::BadReply,
        Reason::Tls,
        Reason::Proxy,
        Reason::ReplayMiss,
    ] {
        assert!(unfinished(why), "{why:?}");
    }
    assert!(!unfinished(Reason::Rejected));
    assert!(!unfinished(Reason::NotFound));
}

/// Theraflu's eight sets, whose saved replies left the product-line case for smaller brands
/// of two sets (1431), still show five and count the rest.
#[test]
fn a_line_of_more_than_five_sets_shows_five_and_counts_the_rest() {
    let sets: Vec<Vec<String>> = (1..=8)
        .map(|n| vec![format!("drug{n}"), "acetaminophen".to_owned()])
        .collect();
    let note = line_note("Theraflu", &sets);
    assert!(note.starts_with(
        "MyChem lists products sold as Theraflu with 8 different sets of ingredients \
         (drug1 and acetaminophen; drug2 and acetaminophen; drug3 and acetaminophen; \
         drug4 and acetaminophen; drug5 and acetaminophen; and 3 more), and none"
    ));
    assert!(!line_note("Akynzeo", &sets[..2]).contains("more"));
}

/// Norco's product rows say "Hydrocodone/APAP"; the records they are filed under are
/// hydrocodone's and acetaminophen's, so the reason names acetaminophen, not apap.
#[test]
fn an_abbreviated_component_takes_the_name_of_the_one_record_left() {
    fn owned(names: &[&str]) -> Vec<String> {
        names.iter().map(|name| (*name).to_owned()).collect()
    }
    let apap = owned(&["apap"]);
    assert_eq!(
        as_records_name(
            owned(&["apap", "hydrocodone"]),
            &owned(&["Acetaminophen", "Hydrocodone bitartrate"]),
            &apap
        ),
        owned(&["acetaminophen", "hydrocodone"])
    );
    // A record of another drug, or a count that differs, renames nothing.
    assert_eq!(
        as_records_name(
            owned(&["apap", "hydrocodone"]),
            &owned(&["Hydrocodone"]),
            &apap
        ),
        owned(&["apap", "hydrocodone"])
    );
    assert_eq!(
        as_records_name(
            owned(&["budesonide", "formoterol"]),
            &owned(&["Budesonide", "Formoterol fumarate"]),
            &apap
        ),
        owned(&["budesonide", "formoterol"])
    );
    // A name the rows spell out keeps it, though its record is named otherwise.
    assert_eq!(
        as_records_name(
            owned(&["aspirin", "butalbital", "caffeine"]),
            &owned(&["Acetylsalicylic acid", "Butalbital", "Caffeine"]),
            &apap
        ),
        owned(&["aspirin", "butalbital", "caffeine"])
    );
}
