//! A source name holding a quote stays one phrase in a Boolean name group. PubMed has no escape
//! inside a phrase, so there the quote becomes a space; the other providers take it escaped.
//! Inside test: query quoting is a parser boundary, and no recorded drug has a synonym with a
//! quote to reach it from a command.
use super::search_names::{alternatives, pubmed_alternatives, stated};
use biodata::Text;

type Check = Result<(), Box<dyn std::error::Error>>;

#[test]
fn a_quote_in_a_name_does_not_end_its_phrase() -> Check {
    let input = Text::new("Cortef")?;
    let names = stated(vec![Text::new("Cortef")?, Text::new(r#"Hc "x" OR y"#)?]);
    assert_eq!(
        pubmed_alternatives(&names, &input).as_str(),
        r#"("Cortef" OR "Hc  x  OR y")"#,
        "PubMed: the quote is a space, so OR stays inside the phrase"
    );
    assert_eq!(
        alternatives(&names, &input).as_str(),
        r#"("Cortef" OR "Hc \"x\" OR y")"#,
        "other providers: the quote is escaped"
    );
    Ok(())
}
