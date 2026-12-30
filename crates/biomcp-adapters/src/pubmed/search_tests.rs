//! PubMed ESearch notices carry only warnings that name something. Recorded command replies
//! with rows hold no warning list, so the empty lists NCBI sends are checked here.
use super::{raw, search_result};
use biomcp_fetch::Reply;
use biomcp_types::SourceNotice;

#[test]
fn empty_warning_lists_make_no_notice() {
    let reply: raw::Search = serde_json::from_str(
        r#"{"esearchresult":{"count":"0","retmax":"0","retstart":"0","idlist":[],
        "errorlist":{"phrasesnotfound":[],"fieldsnotfound":[]},
        "warninglist":{"phrasesignored":[],"quotedphrasesnotfound":["\"x y\""],
        "outputmessages":["No items found."]}}}"#,
    )
    .expect("reply");
    let names: Vec<_> = search_result(reply.esearchresult)
        .notices
        .into_iter()
        .map(|notice| match notice {
            SourceNotice::PubmedWarning { name, phrases } => (name, phrases.len()),
            other => panic!("unexpected notice {other:?}"),
        })
        .collect();
    assert_eq!(
        names,
        [
            ("outputmessages".to_owned(), 1),
            ("quotedphrasesnotfound".to_owned(), 1)
        ]
    );
}

/// PubMed's messages for `[18F]FDG zzzzqq`, `[zzzzqq]` and `#1 zzzzqq` on 2026-12-30.
#[test]
fn a_dropped_bracket_leaves_an_empty_answer_and_a_refused_term_does_not() {
    let answers = |messages: &str| {
        let reply: raw::Search = serde_json::from_str(&format!(
            r#"{{"esearchresult":{{"count":"0","retmax":"0","retstart":"0","idlist":[],
            "warninglist":{{"outputmessages":{messages}}}}}}}"#
        ))
        .expect("reply");
        reply.check().is_ok()
    };
    assert!(answers(r#"["[","No items found."]"#));
    assert!(answers(r#"["[","]","No items found."]"#));
    assert!(!answers(r##"["Wrong subquery #1","No items found."]"##));
}
