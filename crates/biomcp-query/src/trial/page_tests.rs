//! Shape checks: an earlier refusal survives a clean ClinicalTrials.gov page (synthetic page),
//! and which letter cases an exact condition search adds.
use super::condition::case_spellings;
use super::{apply_page, ctgov, empty};
use biodata::Text;
use biomcp_types::TrialSearch;

type Check = Result<(), Box<dyn std::error::Error>>;

#[test]
fn earlier_refusal_survives_a_clean_page() -> Check {
    let query: TrialSearch = serde_json::from_str(r#"{"query":"melanoma"}"#)?;
    let mut outcome = empty(&query);
    outcome.dropped = true;
    let page = ctgov::SearchPage {
        refusals: biomcp_adapters::Refusal::None,
        received: 0,
        items: Vec::new(),
        problems: Vec::new(),
        condition_word_mismatch: false,
        gene_contexts: Vec::new(),
        codon_only: Vec::new(),
        codon_error: None,
        total: Some(0),
        count_error: None,
        count_request: None,
        next: None,
    };
    apply_page(&query, &query, false, None, &mut outcome, page);
    assert!(outcome.dropped, "a clean page cleared an earlier refusal");
    Ok(())
}

fn texts(values: &[&str]) -> Result<Vec<Text>, Box<dyn std::error::Error>> {
    Ok(values
        .iter()
        .map(|value| Text::new(value))
        .collect::<Result<_, _>>()?)
}

#[test]
fn one_condition_adds_its_letter_cases() -> Check {
    let (spellings, capped) = case_spellings(&texts(&["breast cancer"])?, &[]);
    let wanted = texts(&["breast cancer", "Breast Cancer", "Breast cancer"])?;
    assert_eq!(spellings.as_ref(), wanted.as_slice(), "letter cases");
    assert!(!capped, "nothing was left out");
    Ok(())
}

#[test]
fn the_condition_limit_says_a_letter_case_was_left_out() -> Check {
    let (spellings, capped) = case_spellings(&texts(&["breast cancer", "lung cancer"])?, &[]);
    assert_eq!(spellings.len(), 5, "one search takes five conditions");
    assert!(capped, "\"Lung cancer\" was left out");
    Ok(())
}

#[test]
fn a_word_in_capitals_keeps_them() -> Check {
    for typed in ["ALL", "AS", "AIDS"] {
        let (spellings, capped) = case_spellings(&texts(&[typed])?, &[]);
        assert_eq!(spellings.as_ref(), texts(&[typed])?.as_slice(), "{typed}");
        assert!(!capped, "{typed}: nothing was left out");
    }
    let (spellings, _) = case_spellings(&texts(&["HIV infections"])?, &[]);
    let wanted = texts(&["HIV infections", "HIV Infections"])?;
    assert_eq!(
        spellings.as_ref(),
        wanted.as_slice(),
        "HIV stays in capitals"
    );
    Ok(())
}
