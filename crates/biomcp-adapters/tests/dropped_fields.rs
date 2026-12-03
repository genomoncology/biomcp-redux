//! Native fields that disappear across the public adapter boundary.
use biomcp_adapters::ctgov;
use biomcp_fetch::{Fetch, FetchConfig, Mode};
use serde_json::Value;
use std::{collections::BTreeSet, fs, path::Path, time::Duration};

#[path = "dropped_fields/paths.rs"]
mod paths;

type Check<T = ()> = Result<T, Box<dyn std::error::Error>>;

fn check(
    recording: &str,
    dropped: &str,
    project: impl Fn(&Fetch) -> Check<Value>,
) -> Check {
    let path = Path::new(recording);
    let file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/replies")
        .join(path);
    let mut record: Value = serde_json::from_slice(&fs::read(&file)?)?;
    let body = record
        .pointer("/exchanges/0/body/value")
        .filter(|body| body.is_object() || body.is_array())
        .ok_or("recorded JSON body missing")?
        .clone();
    let temp = tempfile::tempdir()?;
    let dir = temp.path().join("replay");
    let source = path.parent().and_then(Path::file_name).ok_or("source directory")?;
    fs::create_dir_all(dir.join(source))?;
    let output = dir.join(source).join(path.file_name().ok_or("recording name")?);
    biomcp_test_support::recordings::cache_acquisition(&mut record, 42);
    let mut replay = |candidate: Value| -> Check<Value> {
        *record.pointer_mut("/exchanges/0/body/value").ok_or("body missing")? = candidate;
        fs::write(&output, serde_json::to_vec(&record)?)?;
        let fetch = Fetch::open(FetchConfig {
            mode: Mode::Replay { dir: dir.clone() },
            ..Default::default()
        })?;
        project(&fetch)
    };
    let baseline = replay(body.clone())?;
    let mut fields = BTreeSet::new();
    paths::paths(&body, &mut Vec::new(), &mut fields);
    let mut actual = BTreeSet::new();
    for field in fields {
        let mut candidate = body.clone();
        paths::remove(&mut candidate, &field);
        if replay(candidate).is_ok_and(|projection| projection == baseline) {
            actual.insert(paths::pointer(&field));
        }
    }
    let expected: BTreeSet<_> = dropped
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(str::to_owned)
        .collect();
    if actual != expected {
        return Err(format!(
            "{recording} dropped fields changed\n{}",
            actual.iter().map(|path| format!("DROPPED {path}")).collect::<Vec<_>>().join("\n")
        ).into());
    }
    Ok(())
}

#[test]
fn recorded_ctgov_dropped_fields() -> Check {
    check(
        "trial/get/NCT04303780/ctgov/2a717e30f4d99aff554b4c5972dbcdfb329fc58a0b620d06354171fb2df9d49b.json",
        "",
        |fetch| {
            let leg = fetch.leg(&ctgov::SPEC, fetch.deadline(Duration::from_secs(20)));
            let (detail, _) = ctgov::detail::get(&leg, "NCT04303780".parse()?)?;
            Ok(serde_json::to_value(detail)?)
        },
    )
}
