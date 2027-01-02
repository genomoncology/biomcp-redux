//! Every search option that takes text either is compared with the source's own words, and its
//! search says so, or stands here with the reason why a zero under it needs no notice (1754).
use serde_json::Value;
use std::collections::BTreeSet;

const ANY: &str = "";
const OTHER: &[(&str, &[&str], &str)] = &[
    (
        ANY,
        &[
            "pool",
            "next_page",
            "snapshot",
            "name_snapshot",
            "bundle_revision",
        ],
        "a token that an earlier reply gave",
    ),
    (ANY, &["lat", "lon", "distance"], "a number with its unit"),
    (
        ANY,
        &["query", "text", "keyword"],
        "the search text itself, looked for in whole records",
    ),
    (
        ANY,
        &["variant", "mutation"],
        "a change that BioMCP parses; the reply says when it can't",
    ),
    (
        ANY,
        &["gene", "drug", "intervention", "drug_stages"],
        "looked up first; the reply says when no source knows the name",
    ),
    (
        ANY,
        &["product_code", "postal_code"],
        "a code, which has one spelling",
    ),
    (
        "pgx",
        &["cpic_level"],
        "a letter level, which has one spelling",
    ),
    ("diagnostic", &["condition_id"], "an identifier"),
    ("disease", &["hpo_release"], "a release name"),
    ("gwas", &["p_value"], "a number"),
    (
        "trial",
        &["arms_for"],
        "no filter: it picks which arms are shown",
    ),
];

/// Whether the property takes free text: `Text` or a bare string, alone or in a list.
fn text(property: &Value) -> bool {
    let has = |key: &str| property.get(key);
    has("$ref").is_some_and(|name| name == "#/$defs/Text")
        || (has("type").is_some_and(|kind| {
            kind == "string"
                || kind
                    .as_array()
                    .is_some_and(|all| all.contains(&"string".into()))
        }) && has("enum").is_none())
        || has("items").is_some_and(text)
        || ["anyOf", "oneOf"]
            .into_iter()
            .filter_map(has)
            .filter_map(Value::as_array)
            .any(|all| all.iter().any(text))
}

pub(super) fn every_text_option_states_whether_it_takes_the_sources_words()
-> Result<(), serde_json::Error> {
    let schema: Value = serde_json::from_str(include_str!("../../schemas/request.json"))?;
    let (mut problems, mut used) = (Vec::new(), BTreeSet::new());
    let commands = schema.get("oneOf").and_then(Value::as_array);
    for options in commands
        .into_iter()
        .flatten()
        .filter_map(|c| c.get("properties"))
    {
        let Some(entity) = options
            .pointer("/command/const")
            .and_then(Value::as_str)
            .and_then(|name| name.strip_prefix("search-"))
        else {
            continue;
        };
        let stated = biomcp_types::source_words(entity);
        for option in stated {
            if options.get(option).is_none() {
                problems.push(format!("{entity} has no option {option}"));
            }
        }
        for (option, property) in options.as_object().into_iter().flatten() {
            let reason = OTHER.iter().position(|(of, names, _)| {
                (*of == ANY || *of == entity) && names.contains(&option.as_str())
            });
            let marked = stated.contains(&option.as_str());
            if option != "command" && text(property) && marked == reason.is_some() {
                problems.push(format!(
                    "search {entity} {option}: put it in the search's SOURCE_WORDS when a source \
                     compares it with its own words, otherwise here with the reason, not both"
                ));
            }
            used.extend(reason.map(|row| (row, option.clone())));
        }
    }
    for (row, (_, names, _)) in OTHER.iter().enumerate() {
        for name in *names {
            if !used.contains(&(row, (*name).to_owned())) {
                problems.push(format!("no search has the option {name} named here"));
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    Ok(())
}
