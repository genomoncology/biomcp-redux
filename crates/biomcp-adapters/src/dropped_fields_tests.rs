//! Compare each recorded source property with the real adapter projection.
use serde_json::Value;
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Step<'a> {
    Key(&'a str),
    Item,
}

fn paths<'a>(value: &'a Value, path: &mut Vec<Step<'a>>, found: &mut BTreeSet<Vec<Step<'a>>>) {
    match value {
        Value::Object(object) => {
            for (key, member) in object {
                path.push(Step::Key(key));
                found.insert(path.clone());
                paths(member, path, found);
                path.pop();
            }
        }
        Value::Array(items) => {
            path.push(Step::Item);
            for item in items {
                paths(item, path, found);
            }
            path.pop();
        }
        _ => {}
    }
}

fn remove(value: &mut Value, path: &[Step<'_>]) {
    match (value, path) {
        (Value::Object(object), [Step::Key(key)]) => {
            object.remove(*key);
        }
        (Value::Object(object), [Step::Key(key), rest @ ..]) => {
            if let Some(member) = object.get_mut(*key) {
                remove(member, rest);
            }
        }
        (Value::Array(items), [Step::Item, rest @ ..]) => {
            for item in items {
                remove(item, rest);
            }
        }
        _ => {}
    }
}

fn pointer(path: &[Step<'_>]) -> String {
    path.iter()
        .map(|step| match step {
            Step::Key(key) => format!("/{}", key.replace('~', "~0").replace('/', "~1")),
            Step::Item => "/*".into(),
        })
        .collect()
}

/// The fixtures store a replay envelope around the actual source response.
pub(super) fn recorded_body(
    recording: &str,
    part: &str,
) -> Result<Value, Box<dyn std::error::Error>> {
    let envelope: Value = serde_json::from_str(recording)?;
    envelope
        .pointer(&format!("/exchanges/0/body/value{part}"))
        .cloned()
        .ok_or_else(|| "recorded source body missing".into())
}

/// A path is dropped when removing it from all array members leaves the projection unchanged.
pub(super) fn check(
    source: &str,
    body: Value,
    expected: &str,
    project: impl Fn(Value) -> serde_json::Result<Value>,
) -> serde_json::Result<()> {
    let original = project(body.clone())?;
    let mut all = BTreeSet::new();
    paths(&body, &mut Vec::new(), &mut all);
    let dropped: BTreeSet<_> = all
        .into_iter()
        .filter(|path| {
            let mut candidate = body.clone();
            remove(&mut candidate, path);
            project(candidate).ok().as_ref() == Some(&original)
        })
        .map(|path| pointer(&path))
        .collect();
    let expected: BTreeSet<_> = expected
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .collect();
    let actual = dropped.iter().map(String::as_str).collect::<BTreeSet<_>>();
    assert!(
        actual == expected,
        "{source} dropped-field inventory changed.\n{}",
        dropped
            .iter()
            .map(|path| format!("DROPPED {source} {path}\n"))
            .collect::<String>(),
    );
    Ok(())
}

#[test]
fn recorded_ctgov_fields() -> Result<(), Box<dyn std::error::Error>> {
    let body = recorded_body(
        include_str!(
            "../../../tests/replies/trial/get/NCT04303780/ctgov/2a717e30f4d99aff554b4c5972dbcdfb329fc58a0b620d06354171fb2df9d49b.json"
        ),
        "",
    )?;
    check(
        "ctgov",
        body,
        include_str!("../tests/dropped-fields/ctgov.txt"),
        |body| crate::ctgov::detail::dropped_field_projection(body),
    )?;
    Ok(())
}

#[test]
fn recorded_nci_fields() -> Result<(), Box<dyn std::error::Error>> {
    let body = recorded_body(
        include_str!(
            "../../../tests/replies/nci/adapter-values/nci/0ff7f0680eaac3c3449fdeaf1991cb1d45fc79a573dd082b98072969924be141.json"
        ),
        "",
    )?;
    check(
        "nci",
        body,
        include_str!("../tests/dropped-fields/nci.txt"),
        |body| crate::nci::dropped_field_projection(body),
    )?;
    Ok(())
}

#[test]
fn recorded_faers_fields() -> Result<(), Box<dyn std::error::Error>> {
    let body = recorded_body(
        include_str!(
            "../../../tests/replies/adverse-event/faers-recorded-labels/faers/df82d5e9e15361c3ba9b687580b85962fcbf0e69b971da71d3a91813763d7adf.json"
        ),
        "/results/0",
    )?;
    check(
        "faers",
        body,
        include_str!("../tests/dropped-fields/faers.txt"),
        |body| crate::faers::dropped_field_projection(body),
    )?;
    Ok(())
}
