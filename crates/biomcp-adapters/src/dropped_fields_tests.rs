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
        .filter_map(|path| {
            let mut candidate = body.clone();
            remove(&mut candidate, &path);
            (project(candidate).ok().as_ref() == Some(&original)).then(|| pointer(&path))
        })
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
