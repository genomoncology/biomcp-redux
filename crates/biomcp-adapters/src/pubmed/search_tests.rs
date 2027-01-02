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

/// PubMed's replies on 2027-01-02 to the typed words in each comment: an OR or a NOT counts only
/// between typed terms, never inside one term's own expansion, whose spelling the translation
/// changes (`tumor's` to `tumor s`, `kras protein, human` to `kras protein human`).
#[test]
fn an_operator_is_read_between_typed_terms_and_not_inside_an_expansion() {
    for (reply, read_or, read_not) in [
        // BRAF or KRAS
        (
            r#"{"esearchresult": {"count": "57149", "retmax": "0", "retstart": "0", "idlist": [], "translationset": [{"from": "KRAS", "to": "\"kras protein, human\"[Supplementary Concept] OR \"kras protein, human\"[All Fields] OR \"kras\"[All Fields]"}], "querytranslation": "\"BRAF\"[All Fields] OR \"kras protein human\"[Supplementary Concept] OR \"kras protein human\"[All Fields] OR \"kras\"[All Fields]"}}"#,
            true,
            false,
        ),
        // BRAF not KRAS
        (
            r#"{"esearchresult": {"count": "23061", "retmax": "0", "retstart": "0", "idlist": [], "translationset": [{"from": "KRAS", "to": "\"kras protein, human\"[Supplementary Concept] OR \"kras protein, human\"[All Fields] OR \"kras\"[All Fields]"}], "querytranslation": "\"BRAF\"[All Fields] NOT (\"kras protein human\"[Supplementary Concept] OR \"kras protein human\"[All Fields] OR \"kras\"[All Fields])"}}"#,
            false,
            true,
        ),
        // tumor trees
        (
            r#"{"esearchresult": {"count": "4801", "retmax": "0", "retstart": "0", "idlist": [], "translationset": [{"from": "tumor", "to": "\"cysts\"[MeSH Terms] OR \"cysts\"[All Fields] OR \"cyst\"[All Fields] OR \"neurofibroma\"[MeSH Terms] OR \"neurofibroma\"[All Fields] OR \"neurofibromas\"[All Fields] OR \"tumor's\"[All Fields] OR \"tumoral\"[All Fields] OR \"tumorous\"[All Fields] OR \"tumour\"[All Fields] OR \"neoplasms\"[MeSH Terms] OR \"neoplasms\"[All Fields] OR \"tumor\"[All Fields] OR \"tumour's\"[All Fields] OR \"tumoural\"[All Fields] OR \"tumourous\"[All Fields] OR \"tumours\"[All Fields] OR \"tumors\"[All Fields]"}, {"from": "trees", "to": "\"tree's\"[All Fields] OR \"trees\"[MeSH Terms] OR \"trees\"[All Fields]"}], "querytranslation": "(\"cysts\"[MeSH Terms] OR \"cysts\"[All Fields] OR \"cyst\"[All Fields] OR \"neurofibroma\"[MeSH Terms] OR \"neurofibroma\"[All Fields] OR \"neurofibromas\"[All Fields] OR \"tumor s\"[All Fields] OR \"tumoral\"[All Fields] OR \"tumorous\"[All Fields] OR \"tumour\"[All Fields] OR \"neoplasms\"[MeSH Terms] OR \"neoplasms\"[All Fields] OR \"tumor\"[All Fields] OR \"tumour s\"[All Fields] OR \"tumoural\"[All Fields] OR \"tumourous\"[All Fields] OR \"tumours\"[All Fields] OR \"tumors\"[All Fields]) AND (\"tree s\"[All Fields] OR \"trees\"[MeSH Terms] OR \"trees\"[All Fields])"}}"#,
            false,
            false,
        ),
        // lung cancer
        (
            r#"{"esearchresult": {"count": "517718", "retmax": "0", "retstart": "0", "idlist": [], "translationset": [{"from": "lung cancer", "to": "\"lung neoplasms\"[MeSH Terms] OR (\"lung\"[All Fields] AND \"neoplasms\"[All Fields]) OR \"lung neoplasms\"[All Fields] OR (\"lung\"[All Fields] AND \"cancer\"[All Fields]) OR \"lung cancer\"[All Fields]"}], "querytranslation": "\"lung neoplasms\"[MeSH Terms] OR (\"lung\"[All Fields] AND \"neoplasms\"[All Fields]) OR \"lung neoplasms\"[All Fields] OR (\"lung\"[All Fields] AND \"cancer\"[All Fields]) OR \"lung cancer\"[All Fields]"}}"#,
            false,
            false,
        ),
        // hepatitis B or C in the elderly
        (
            r#"{"esearchresult": {"count": "565408", "retmax": "0", "retstart": "0", "idlist": [], "translationset": [{"from": "hepatitis B", "to": "\"hepatitis b\"[MeSH Terms] OR \"hepatitis b\"[All Fields]"}, {"from": "elderly", "to": "\"aged\"[MeSH Terms] OR \"aged\"[All Fields] OR \"elderly\"[All Fields] OR \"elderlies\"[All Fields] OR \"elderly's\"[All Fields] OR \"elderlys\"[All Fields]"}], "querytranslation": "\"hepatitis b\"[MeSH Terms] OR \"hepatitis b\"[All Fields] OR (\"C\"[All Fields] AND (\"aged\"[MeSH Terms] OR \"aged\"[All Fields] OR \"elderly\"[All Fields] OR \"elderlies\"[All Fields] OR \"elderly s\"[All Fields] OR \"elderlys\"[All Fields]))", "warninglist": {"phrasesignored": ["in", "the"], "quotedphrasesnotfound": [], "outputmessages": []}}}"#,
            true,
            false,
        ),
    ] {
        let reply: raw::Search = serde_json::from_str(reply).expect("reply");
        let ids = search_result(reply.esearchresult);
        assert_eq!((ids.read_or, ids.read_not), (read_or, read_not));
    }
}

/// PubMed splits a quoted phrase it did not find into words and lists no expansion for them.
#[test]
fn a_split_phrase_tells_nothing_about_an_or() {
    let reply: raw::Search = serde_json::from_str(
        r#"{"esearchresult":{"count":"3","retmax":"0","retstart":"0","idlist":[],
        "translationset":[],
        "querytranslation":"(\"readi\"[All Fields] OR \"ready\"[All Fields]) AND \"ever\"[All Fields]",
        "warninglist":{"phrasesignored":[],"quotedphrasesnotfound":["\"ready ever\""],
        "outputmessages":[]}}}"#,
    )
    .expect("reply");
    let ids = search_result(reply.esearchresult);
    assert_eq!((ids.read_or, ids.read_not), (false, false));
}
