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
        r#"("Cortef"[All Fields] OR "Hc  x  OR y"[All Fields])"#,
        "PubMed: the quote is a space, so OR stays inside the phrase"
    );
    assert_eq!(
        alternatives(&names, &input).as_str(),
        r#"("Cortef" OR "Hc \"x\" OR y")"#,
        "other providers: the quote is escaped"
    );
    Ok(())
}

/// Every name ChEMBL states for the 73 probe brands and six single-drug brands, read as a name
/// lookup's fallback names, through each search command's query builder (1450). No builder may
/// cut a name into its words: PubMed gets tagged phrases, the other Boolean providers and openFDA
/// quoted phrases, and the ranked providers only whole names that the record states, none of them
/// another one with a salt's word after it.
/// Inside test: the builders are the boundary where a name becomes source syntax, and the
/// fallback for 103 molecules is not reachable from recorded command replies at a fair cost.
#[test]
fn fallback_names_stay_whole() -> Check {
    let fixture: serde_json::Value = serde_json::from_str(include_str!(
        "search_names_tests/chembl-fallback-names.json"
    ))?;
    let molecules = fixture
        .get("molecules")
        .and_then(serde_json::Value::as_array)
        .ok_or("no molecules")?;
    let mut wrong = Vec::new();
    for molecule in molecules {
        wrong.extend(sweep(molecule)?);
    }
    assert!(molecules.len() > 100, "the sweep read {}", molecules.len());
    assert_eq!(wrong, Vec::<String>::new());
    Ok(())
}

/// What one molecule's fallback names would send cut, or with a salt's word.
fn sweep(molecule: &serde_json::Value) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    use super::name_fit::{capped, ranked_terms};
    let text = |value: &serde_json::Value| -> Result<Text, Box<dyn std::error::Error>> {
        Ok(Text::new(value.as_str().ok_or("a name that is not text")?)?)
    };
    let input = text(molecule.pointer("/brands/0").ok_or("no brand")?)?;
    let preferred: Vec<String> = molecule
        .get("pref_name")
        .and_then(serde_json::Value::as_str)
        .map(str::to_owned)
        .into_iter()
        .collect();
    let synonyms = molecule
        .get("synonyms")
        .and_then(serde_json::Value::as_array);
    let names: Vec<Text> = molecule
        .get("pref_name")
        .into_iter()
        .chain(synonyms.into_iter().flatten())
        .map(text)
        .collect::<Result<_, _>>()?;
    let mut wrong = Vec::new();
    let ranked = (preferred.as_slice(), &[][..]);
    let kept = capped(
        names.clone(),
        ranked,
        &input,
        usize::MAX,
        (
            super::search_names::any,
            super::search_names::Corpus::Pubmed,
        ),
    )
    .names;
    let kept = stated(kept);
    let pubmed = pubmed_alternatives(&kept, &input);
    if !phrases(pubmed.as_str(), "[All Fields]") {
        wrong.push(format!("{input}: PubMed {}", pubmed.as_str()));
    }
    let group = alternatives(&kept, &input);
    if !phrases(group.as_str(), "") {
        wrong.push(format!("{input}: group {}", group.as_str()));
    }
    for name in &kept {
        let phrase = biomcp_types::openfda_phrase(name.as_str());
        if !(phrase.len() > 2 && phrase.starts_with('"') && phrase.ends_with('"')) {
            wrong.push(format!("{input}: openFDA {phrase}"));
        }
    }
    for term in ranked_terms(Some(&input), &kept) {
        let extends = |name: &biomcp_types::SearchName| {
            biomcp_types::DrugNameMatch::extends(term.as_str(), name.as_str())
                && super::name_fit::unusable(name.as_str()).is_none()
        };
        if !names.contains(term.text())
            || (term.text() != &input && kept.iter().any(extends))
        {
            wrong.push(format!("{input}: ranked {}", term.as_str()));
        }
    }
    Ok(wrong)
}

/// Exkivity's ChEMBL record is the succinate salt; the fallback also searches the molecule's
/// names, as the finished lookup does through the salt's base record (1450).
#[test]
fn a_salt_record_fallback_also_names_the_molecule() -> Check {
    use super::name_gather::with_molecule_names;
    let names = [
        "MOBOCERTINIB SUCCINATE",
        "AP-32788 SUCCINATE",
        "Exkivity",
        "TAK-788 SUCCINATE",
        "Mobocertinib succinate",
    ]
    .into_iter()
    .map(Text::new)
    .collect::<Result<Vec<_>, _>>()?;
    let widened = with_molecule_names(names, "MOBOCERTINIB SUCCINATE", "MOBOCERTINIB");
    let added: Vec<&str> = widened.iter().skip(5).map(Text::as_str).collect();
    assert_eq!(added, ["MOBOCERTINIB", "AP-32788", "TAK-788"]);
    Ok(())
}

/// Whether a Boolean group is only quoted phrases, each followed by `tag`, joined by OR.
fn phrases(group: &str, tag: &str) -> bool {
    let Some(mut rest) = group.strip_prefix('(').and_then(|g| g.strip_suffix(')')) else {
        return false;
    };
    loop {
        let Some(after) = rest.strip_prefix('"') else {
            return false;
        };
        let mut end = None;
        let mut escaped = false;
        for (at, c) in after.char_indices() {
            match c {
                '\\' if !escaped => escaped = true,
                '"' if !escaped => {
                    end = Some(at);
                    break;
                }
                _ => escaped = false,
            }
        }
        let Some(end) = end else {
            return false;
        };
        let Some(after) = after
            .get(end + 1..)
            .and_then(|after| after.strip_prefix(tag))
        else {
            return false;
        };
        if after.is_empty() {
            return true;
        }
        let Some(after) = after.strip_prefix(" OR ") else {
            return false;
        };
        rest = after;
    }
}
