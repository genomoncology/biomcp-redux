//! Native fields that disappear across the public adapter boundary.
//!
//! Each inventory describes one retained reply and adapter operation. A JSON
//! path containing `*` denotes the same field in every array member. XML paths
//! name elements or attributes, and table paths name publisher columns.
use biomcp_fetch::{Fetch, Leg};
use std::{collections::BTreeSet, fmt::Debug};

#[path = "dropped_fields/body.rs"]
mod body;
#[path = "dropped_fields/replay.rs"]
mod replay;
use body::Format;
use replay::Replay;

type Check<T = ()> = Result<T, Box<dyn std::error::Error>>;

fn check<T: Debug, E: Debug>(
    recording: &str,
    format: Format,
    companions: bool,
    dropped: &str,
    project: impl Fn(&Fetch, &Leg<'_>) -> Result<T, E>,
) -> Check {
    let mut replay = Replay::open(recording, companions)?;
    let body = replay.body()?;
    let actual = inventory(recording, &mut replay, &body, format, project)?;
    verify(recording, dropped, &actual)
}

fn inventory<T: Debug, E: Debug>(
    recording: &str,
    replay: &mut Replay,
    body: &serde_json::Value,
    format: Format,
    project: impl Fn(&Fetch, &Leg<'_>) -> Result<T, E>,
) -> Check<BTreeSet<String>> {
    let baseline = replay
        .project(body, &project)?
        .map_err(|error| format!("{recording}: baseline replay failed: {error:?}"))?;
    if replay
        .project(&serde_json::Value::from(""), &project)?
        .is_ok_and(|empty| empty == baseline)
    {
        return Err(
            format!("{recording}: clearing the recorded body did not affect the adapter").into(),
        );
    }
    body::dropped(body, format, |candidate| {
        Ok(replay
            .project(&candidate, &project)?
            .is_ok_and(|projection| projection == baseline))
    })
}

fn verify(recording: &str, dropped: &str, actual: &BTreeSet<String>) -> Check {
    let expected: BTreeSet<_> = dropped
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(str::to_owned)
        .collect();
    if *actual != expected {
        return Err(format!(
            "{recording} dropped fields changed\n{}",
            actual
                .iter()
                .map(|path| format!("DROPPED {path}"))
                .collect::<Vec<_>>()
                .join("\n")
        )
        .into());
    }
    Ok(())
}

// A fresh replay runs the actual parser and adapter mapping for every removal.
macro_rules! source {
    ($name:ident, $recording:literal, |$leg:ident| $projection:expr) => {
        source!($name, $recording, Format::Json, false, |_fetch, $leg| {
            $projection
        });
    };
    ($name:ident, $recording:literal, $format:expr, $companions:expr,
        |$fetch:ident, $leg:ident| $projection:expr) => {
        #[test]
        fn $name() -> Check {
            check(
                $recording,
                $format,
                $companions,
                include_str!(concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/tests/dropped_fields/",
                    stringify!($name),
                    ".txt"
                )),
                |$fetch, $leg| $projection,
            )
        }
    };
}

#[path = "dropped_fields/bundles.rs"]
mod bundles;
#[path = "dropped_fields/local.rs"]
mod local;
#[path = "dropped_fields/protobuf.rs"]
mod protobuf;
#[path = "dropped_fields/sources.rs"]
mod sources;

#[test]
fn every_direct_adapter_has_an_inventory() -> Check {
    let registered: BTreeSet<_> = biomcp_adapters::registry::sources()
        .map(|spec| spec.source.to_string().replace('-', "_"))
        .collect();
    let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/dropped_fields");
    let mut inventories = BTreeSet::new();
    for entry in std::fs::read_dir(directory)? {
        let filename = entry?.file_name();
        if let Some(name) = filename.to_str().and_then(|name| name.strip_suffix(".txt")) {
            inventories.insert(name.to_owned());
        }
    }
    assert_eq!(inventories, registered, "direct-source inventory coverage");
    Ok(())
}
