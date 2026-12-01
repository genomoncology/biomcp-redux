//! A stale name lookup stays in the reply as skipped evidence when a later name source answers.
use super::super::{
    configuration::{cached, invoke},
    launch::{Environment, fixtures},
};
use serde_json::{Value, json};
use std::fs;

const NAME_QUERY: &str = "q=%22metformin%22";
const GUIDE: &str = "Stale data did not settle the drug-name lookup.";

pub(super) fn trial() -> libtest_mimic::Trial {
    super::super::transcript::trial(
        "drug-name-search/stale-lookup-stays-as-skipped-evidence",
        || stale_lookup().map_err(Into::into),
    )
}

fn stale_lookup() -> Result<(), String> {
    let env = Environment::new().map_err(|e| e.to_string())?;
    env.config(&json!({"disable_sources": ["openfda-label"]}))
        .map_err(|e| e.to_string())?;
    let case = env.root().join("case");
    let replies = fixtures().join("replies/drug");
    let command = [
        "search",
        "drug",
        "metformin",
        "--source",
        "fda-drug-recall",
        "--limit",
        "3",
    ];
    // MyChem's recorded name reply is cut short at 50 of its rows, so ChEMBL's copy gives the names.
    let recorded = replies.join("recall-widened-names");
    let first = invoke(&env, cached(&command, &case, Some(&recorded)), 0)?;
    if first.get("status") != Some(&json!("complete")) {
        return Err(format!("recorded search was not complete: {first}"));
    }
    let db = rusqlite::Connection::open(case.join("replay.sqlite")).map_err(|e| e.to_string())?;
    let expired = db
        .execute(
            "UPDATE reply SET fresh_until=unixepoch()-1 WHERE source='mychem' AND instr(url, ?1)",
            [NAME_QUERY],
        )
        .map_err(|e| e.to_string())?;
    if expired != 1 {
        return Err(format!(
            "expected one cached MyChem name reply, expired {expired}"
        ));
    }
    // The same search again, with MyChem's name request answering 503, so the cut-short reply
    // is served stale and ChEMBL's copy, still fresh, gives the names.
    let outage = env.root().join("outage");
    fs::create_dir_all(outage.join("mychem")).map_err(|e| e.to_string())?;
    let unavailable = fs::read_dir(replies.join("search-unfinished-names/mychem"))
        .map_err(|e| e.to_string())?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .find(|path| fs::read_to_string(path).is_ok_and(|text| text.contains(NAME_QUERY)))
        .ok_or("authored MyChem name outage")?;
    let name = unavailable.file_name().ok_or("outage file name")?;
    for source in ["fda-drug-recall", "mychem"] {
        let to = outage.join(source);
        fs::create_dir_all(&to).map_err(|e| e.to_string())?;
        for entry in fs::read_dir(recorded.join(source)).map_err(|e| e.to_string())? {
            let path = entry.map_err(|e| e.to_string())?.path();
            if path.file_name() != Some(name) {
                fs::copy(&path, to.join(path.file_name().ok_or("file name")?))
                    .map_err(|e| e.to_string())?;
            }
        }
    }
    fs::copy(&unavailable, outage.join("mychem").join(name)).map_err(|e| e.to_string())?;
    let second = invoke(&env, cached(&command, &case, Some(&outage)), 0)?;
    let kept = second
        .get("sources")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .find(|source| {
            source.get("source") == Some(&json!("mychem"))
                && source.get("state") == Some(&json!("skipped"))
        });
    let guided = kept.is_some_and(|source| source.to_string().contains(GUIDE));
    if second.get("status") != Some(&json!("complete"))
        || second.pointer("/sources/0/notices/1/names")
            != first.pointer("/sources/0/notices/1/names")
        || kept.and_then(|source| source.get("reason")) != Some(&json!("unavailable"))
        || !guided
    {
        return Err(format!(
            "the stale MyChem lookup left the reply, or the recovered search changed: {second}"
        ));
    }
    Ok(())
}
