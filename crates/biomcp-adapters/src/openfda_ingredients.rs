//! Discover whole names among matching records before asking for a native product total.
use crate::openfda::{CountMeta, Envelope, Item};
use biomcp_fetch::{Arg, Input, Leg, Read, RequestError};
use biomcp_types::{Source, openfda_phrase};

#[derive(serde::Deserialize)]
struct Term {
    term: String,
}

impl Item<CountMeta> for Term {}

/// The source's exact ingredient fields among the selected records.
/// A full count page may omit other forms. Keep the ordinary search in that case.
pub fn names(leg: &Leg<'_>, words: &[String]) -> Result<Vec<String>, RequestError> {
    count(leg, field(leg), words, " AND ", None)
}

/// After a joint miss, check whether the parts name ingredients separately.
pub fn separate_names(leg: &Leg<'_>, words: &[String]) -> Result<Vec<String>, RequestError> {
    count(leg, field(leg), words, " OR ", None)
}

/// Kit labels often state the ingredients only in their generic name.
pub fn generic_names(
    leg: &Leg<'_>,
    words: &[String],
    substances: Option<&str>,
) -> Result<Vec<String>, RequestError> {
    count(leg, "openfda.generic_name", words, " AND ", substances)
}

/// The requested words start an ingredient name, ending at a word boundary.
pub fn begins(name: &str, part: &str) -> bool {
    name.get(..part.len())
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case(part))
        && name
            .get(part.len()..)
            .is_some_and(|tail| !tail.starts_with(char::is_alphanumeric))
}

fn field(leg: &Leg<'_>) -> &'static str {
    if leg.spec().source == Source::OpenfdaLabel {
        "openfda.substance_name"
    } else {
        "products.active_ingredients.name"
    }
}

fn count(
    leg: &Leg<'_>,
    field: &str,
    words: &[String],
    join: &str,
    exclude: Option<&str>,
) -> Result<Vec<String>, RequestError> {
    const LIMIT: usize = 1000;
    let endpoint = if leg.spec().source == Source::OpenfdaLabel {
        crate::openfda_label::LABEL
    } else {
        crate::drugsfda::APPLICATION
    };
    let mut search = words
        .iter()
        .map(|word| format!("{field}:{}", openfda_phrase(word)))
        .collect::<Vec<_>>()
        .join(join);
    // Common products have hundreds of spellings. Only names outside
    // the substance query can add a label to its total.
    if let Some(found) = exclude {
        search.push_str(&format!(" AND NOT ({found})"));
    }
    if search.len() > 4096 {
        return Ok(Vec::new());
    }
    let count = format!("{field}.exact");
    let args = [
        ("search", Arg::Text(&search)),
        ("count", Arg::Text(&count)),
        ("limit", Arg::Num(LIMIT as u64)),
    ];
    // A slow count must leave time for the ordinary name and indication search.
    let reply = leg.within(std::time::Duration::from_secs(3), |probe| {
        probe.call(
            &endpoint,
            Input::Params(&args),
            Read::<Envelope<Term, CountMeta>>::json(),
        )
    })?;
    match reply.value {
        Envelope::Page { results, .. } if results.len() < LIMIT => {
            let mut names: Vec<_> = results.into_iter().map(|item| item.term).collect();
            names.sort();
            Ok(names)
        }
        _ => Ok(Vec::new()),
    }
}

/// Require one of the attested exact spellings of each ingredient on the same record.
pub fn ingredients(leg: &Leg<'_>, groups: &[Vec<&str>]) -> String {
    groups
        .iter()
        .map(|group| exact(field(leg), group))
        .collect::<Vec<_>>()
        .join(" AND ")
}

/// Use one native total, including a label that matches both clauses only once.
pub fn selector(ingredients: Option<String>, kits: &[&str]) -> Option<String> {
    let selector = if kits.is_empty() {
        ingredients?
    } else {
        let generic = exact("openfda.generic_name", kits);
        match ingredients {
            Some(names) => format!("({names}) OR {generic}"),
            None => generic,
        }
    };
    (selector.len() <= 4096).then_some(selector)
}

fn exact(field: &str, group: &[&str]) -> String {
    // FDA stores some co-packs with a double bar. Its query parser accepts the
    // Unicode escape for each bar but refuses even a quoted literal bar.
    let phrase = |name: &&str| {
        let escaped = name
            .split('|')
            .map(|s| s.replace('\\', "\\\\").replace('"', "\\\""))
            .collect::<Vec<_>>()
            .join(r"\u007c");
        format!("\"{escaped}\"")
    };
    let alternatives = group.iter().map(phrase).collect::<Vec<_>>().join(" OR ");
    format!("{field}.exact:({alternatives})")
}
