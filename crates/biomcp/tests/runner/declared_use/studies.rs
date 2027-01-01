//! Feature study-catalog: restricted study flags apply to an existing catalog and continuations.
use super::{ACADEMIC, call};
use crate::runner::{configuration::invoke, http::Server, launch::Environment, study_catalog};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{fs, path::Path};
const FLAG: &str = "msk_chord_2024";
const FLAGS: &[(&str, &str)] = &[
    (FLAG, "noncommercial"),
    ("asclc_msk_2024", "noncommercial"),
    ("hcc_msk_2024", "noncommercial"),
    ("msk_ctdna_vte_2024", "noncommercial"),
    ("msk_met_2021", "noncommercial"),
    ("pancreas_msk_2024", "noncommercial"),
    ("panet_msk_2018", "noncommercial"),
    ("prostate_msk_2024", "noncommercial"),
    ("msk_impact_50k_2026", "noncommercial"),
    ("all_phase2_target_2018_pub", "pediatric"),
    ("aml_target_2018_pub", "pediatric"),
    ("nbl_target_2018_pub", "pediatric"),
    ("wt_target_2018_pub", "pediatric"),
    ("rt_target_2018_pub", "pediatric"),
    ("angs_painter_2020", "clinical decision-making"),
    ("angs_painter_2025", "clinical decision-making"),
    ("brca_mbcproject_wagle_2017", "clinical decision-making"),
    ("brca_mbcproject_2022", "clinical decision-making"),
    ("mpcproject_broad_2021", "clinical decision-making"),
];
/// In the catalog, but on no list of read studies.
const UNREAD: &str = "synthetic_1";
const UNCHECKED: &str = "nobody has checked its terms of use yet";
const RESTRICTED: &str = "x-biomcp-use: restricted\r\n";
const COMMERCIAL: &str = "x-biomcp-use: commercial\r\n";

pub(super) fn check() -> Result<(), String> {
    let assets = Environment::new().map_err(|e| e.to_string())?;
    let replay = catalog_recording(&assets)?;
    recurrence_recordings(&replay, FLAG)?;
    recurrence_recordings(&replay, UNREAD)?;
    let mut server = Server::configured_globals(
        "127.0.0.1:0",
        None,
        Some(replay.clone()),
        None,
        None,
        &["--hosted".into()],
    )?;
    // Sync once through the ordinary CLI into the running server's isolated store.
    let env = server.environment();
    let mut sync = env.globals(Some(&replay), false);
    sync.extend(["sync".into(), "cbioportal-studies".into()]);
    invoke(env, sync, 0)?;
    fs::remove_file(replay.join("cbioportal").join(catalog_key())).map_err(|e| e.to_string())?;
    catalog(&server)?;
    tcga(&server)?;
    sections(&server)?;
    recurrence(&server)?;
    unread(&server)?;
    server.stop()
}
fn catalog_recording(assets: &Environment) -> Result<std::path::PathBuf, String> {
    let mut rows = study_catalog::rows();
    rows.as_array_mut().ok_or("catalog")?.truncate(4);
    *rows
        .get_mut(0)
        .and_then(|row| row.get_mut("studyId"))
        .ok_or("first study")? = json!(FLAG);
    *rows
        .get_mut(2)
        .and_then(|row| row.get_mut("studyId"))
        .ok_or("TCGA study")? = json!("brca_tcga");
    *rows
        .get_mut(3)
        .and_then(|row| row.get_mut("studyId"))
        .ok_or("read study")? = json!("brca_metabric");
    for index in [0, 2] {
        *rows
            .get_mut(index)
            .and_then(|row| row.get_mut("description"))
            .ok_or("study description")? = json!("TCGA Pan-Cancer Atlas cohort");
    }
    let template = rows.get(0).ok_or("first study")?.clone();
    for (id, _) in FLAGS.iter().skip(1) {
        let mut row = template.clone();
        *row.get_mut("studyId").ok_or("template study")? = json!(id);
        rows.as_array_mut().ok_or("catalog")?.push(row);
    }
    study_catalog::seed(assets, rows, 200)
}
fn catalog(server: &Server) -> Result<(), String> {
    let first = data(call(
        server,
        &["search", "study", "atlas", "--limit", "1"],
        ACADEMIC,
        false,
    )?)?;
    if first.pointer("/page/total") != Some(&json!(22))
        || first.pointer("/result/items/0/studyId") != Some(&json!(FLAG))
    {
        return Err(format!("academic catalog: {first}"));
    }
    let pool = first
        .pointer("/page/pool/id")
        .and_then(Value::as_str)
        .ok_or("pool")?;
    let args = ["search", "study", "atlas", "--limit", "1", "--pool", pool];
    let restricted = data(call(server, &args, RESTRICTED, false)?)?;
    if restricted.pointer("/page/total") != Some(&json!(2))
        || restricted.pointer("/page/pool/size") != Some(&json!(2))
        || restricted.pointer("/result/items/0/studyId") != Some(&json!("brca_tcga"))
    {
        return Err(format!(
            "restricted retained catalog leaked a flagged study: {restricted}"
        ));
    }
    for (id, reason) in FLAGS {
        notice(&restricted, id, reason)?;
        let direct = data(call(server, &["get", "study", id], RESTRICTED, false)?)?;
        blocked(&direct, id, reason)?;
    }
    notice(&restricted, UNREAD, UNCHECKED)?;
    continuation(server, &restricted)?;
    restored(server, &args)
}
/// Hosting's startup lookup must keep an answer while a flagged study matches the same text.
fn tcga(server: &Server) -> Result<(), String> {
    let reply = data(call(
        server,
        &["search", "study", "TCGA"],
        RESTRICTED,
        false,
    )?)?;
    notice(&reply, FLAG, "noncommercial")?;
    // Hosting's check takes the first cBioPortal row and refuses any other state or a reason.
    if reply.pointer("/sources/0/source") != Some(&json!("cbioportal"))
        || reply.pointer("/sources/0/state") != Some(&json!("ok"))
        || reply.pointer("/sources/0/reason").is_some()
    {
        return Err(format!("restricted TCGA lookup lost its source: {reply}"));
    }
    let items = reply.pointer("/result/items").and_then(Value::as_array);
    if !items.is_some_and(|rows| {
        rows.iter()
            .any(|row| row.get("studyId") == Some(&json!("brca_tcga")))
    }) || reply
        .to_string()
        .contains(&format!("\"studyId\":\"{FLAG}\""))
    {
        return Err(format!("restricted TCGA lookup changed: {reply}"));
    }
    Ok(())
}
fn continuation(server: &Server, restricted: &Value) -> Result<(), String> {
    let next = restricted
        .get("next")
        .and_then(Value::as_array)
        .and_then(|rows| rows.iter().find(|v| v.get("kind") == Some(&json!("page"))))
        .and_then(|v| v.get("args").and_then(Value::as_array))
        .ok_or("filtered continuation")?;
    let next = next
        .iter()
        .map(|v| v.as_str().ok_or("next arg"))
        .collect::<Result<Vec<_>, _>>()?;
    let second = data(call(server, &next, RESTRICTED, false)?)?;
    if second.pointer("/result/items/0/studyId") != Some(&json!("brca_metabric"))
        || second.pointer("/page/total") != Some(&json!(2))
        || second.get("status") != Some(&json!("complete"))
    {
        return Err(format!(
            "filtered continuation changed order or total: {second}"
        ));
    }
    Ok(())
}
fn restored(server: &Server, args: &[&str]) -> Result<(), String> {
    for header in [ACADEMIC, COMMERCIAL] {
        let restored = data(call(server, args, header, false)?)?;
        if restored.pointer("/page/total") != Some(&json!(22))
            || restored.pointer("/page/pool/size") != Some(&json!(22))
            || restored.pointer("/result/items/0/studyId") != Some(&json!(FLAG))
        {
            return Err(format!(
                "restricted read changed the shared snapshot: {restored}"
            ));
        }
        for id in [FLAG, "all_phase2_target_2018_pub", "angs_painter_2020"] {
            let card = data(call(server, &["get", "study", id], header, false)?)?;
            if !card.to_string().contains("Synthetic Atlas 0") {
                return Err(format!("permitted study missing: {card}"));
            }
        }
    }
    Ok(())
}
fn sections(server: &Server) -> Result<(), String> {
    for section in [
        None,
        Some("profiles"),
        Some("sample-lists"),
        Some("files"),
        Some("samples"),
        Some("mutations"),
        Some("all"),
    ] {
        let mut args = vec!["get", "study", FLAG];
        args.extend(section);
        if section == Some("mutations") {
            args.extend(["--gene", "BRAF"]);
        }
        let reply = data(call(server, &args, RESTRICTED, false)?)?;
        blocked(&reply, FLAG, "noncommercial")?;
    }
    Ok(())
}
fn recurrence(server: &Server) -> Result<(), String> {
    let words = [
        "variant",
        "recurrence",
        "NC_000007.13:g.140494253G>A",
        "--source",
        "cbioportal",
        "--gene",
        "BRAF",
        "--study",
        FLAG,
        "--profile",
        "msk_chord_2024_mutations",
        "--sample-set",
        "msk_chord_2024_all",
        "--limit",
        "3",
    ];
    for header in [ACADEMIC, COMMERCIAL] {
        let reply = data(call(server, &words, header, false)?)?;
        if reply.pointer("/result/observed_sample_count") != Some(&json!(1)) {
            return Err(format!("permitted recurrence missing: {reply}"));
        }
    }
    for page in ["0", "1"] {
        let mut args = words.to_vec();
        args.extend(["--page", page]);
        for (id, reason) in [
            (FLAG, "noncommercial"),
            ("all_phase2_target_2018_pub", "pediatric"),
            ("angs_painter_2020", "clinical decision-making"),
        ] {
            *args.get_mut(8).ok_or("study argument")? = id;
            let reply = data(call(server, &args, RESTRICTED, false)?)?;
            blocked(&reply, id, reason)?;
            let count = |field| reply.pointer(field).is_some_and(|v| !v.is_null());
            if count("/result/observed_sample_count") || count("/result/selected_sample_count") {
                return Err(format!("restricted recurrence leaked counts: {reply}"));
            }
        }
    }
    Ok(())
}
/// A study nobody has read is held back; an ID the catalog lacks stays absent.
fn unread(server: &Server) -> Result<(), String> {
    let get = |id: &str, header| data(call(server, &["get", "study", id], header, false)?);
    let reply = get(UNREAD, RESTRICTED)?;
    blocked(&reply, UNREAD, UNCHECKED)?;
    notice(
        &reply,
        "https://www.cbioportal.org/study/summary?id=synthetic_1",
        UNCHECKED,
    )?;
    let capitals = get("SYNTHETIC_1", RESTRICTED)?;
    notice(&capitals, UNREAD, UNCHECKED)?;
    if capitals.to_string().contains("Synthetic Atlas 1") {
        return Err(format!("capitals opened an unread study: {capitals}"));
    }
    let served = get("BRCA_TCGA", RESTRICTED)?;
    if served.pointer("/query/id") != Some(&json!("brca_tcga"))
        || served.pointer("/result/study").is_none()
    {
        return Err(format!("a read study typed in capitals vanished: {served}"));
    }
    let unknown = get("no_such_study", RESTRICTED)?;
    if unknown.get("status") != Some(&json!("absent")) || unknown.to_string().contains(UNCHECKED) {
        return Err(format!("an unknown ID must stay absent: {unknown}"));
    }
    for header in [ACADEMIC, COMMERCIAL] {
        let card = get(UNREAD, header)?;
        if !card.to_string().contains("Synthetic Atlas 1") {
            return Err(format!("permitted study missing: {card}"));
        }
        let reply = data(call(server, &recurrence_words(UNREAD), header, false)?)?;
        if reply.pointer("/result/observed_sample_count") != Some(&json!(1)) {
            return Err(format!("permitted recurrence missing: {reply}"));
        }
    }
    let reply = data(call(server, &recurrence_words(UNREAD), RESTRICTED, false)?)?;
    blocked(&reply, UNREAD, UNCHECKED)?;
    if reply
        .pointer("/result/observed_sample_count")
        .is_some_and(|count| !count.is_null())
    {
        return Err(format!("unread recurrence leaked counts: {reply}"));
    }
    Ok(())
}
/// The recurrence question of the recordings, for UNREAD.
fn recurrence_words(study: &str) -> [&str; 15] {
    [
        "variant",
        "recurrence",
        "NC_000007.13:g.140494253G>A",
        "--source",
        "cbioportal",
        "--gene",
        "BRAF",
        "--study",
        study,
        "--profile",
        "synthetic_1_mutations",
        "--sample-set",
        "synthetic_1_all",
        "--limit",
        "3",
    ]
}
fn data(reply: Value) -> Result<Value, String> {
    reply
        .pointer("/result/structuredContent")
        .cloned()
        .ok_or_else(|| format!("missing tool reply: {reply}"))
}
fn notice(reply: &Value, id: &str, reason: &str) -> Result<(), String> {
    let text = reply.get("sources").ok_or("sources")?.to_string();
    if !text.contains(id) || !text.contains("left out") || !text.contains(reason) {
        return Err(format!("study exclusion has no reason: {reply}"));
    }
    if reply.get("status") != Some(&json!("complete")) {
        return Err(format!("policy omission changed the status: {reply}"));
    }
    if cbioportal(reply).and_then(|s| s.get("use")) != Some(&json!("attribution")) {
        return Err(format!("cBioPortal lost attribution: {reply}"));
    }
    Ok(())
}
/// cBioPortal's source row; a gene's HGNC row may come first (1427).
fn cbioportal(reply: &Value) -> Option<&Value> {
    reply
        .get("sources")
        .and_then(Value::as_array)
        .and_then(|sources| sources.iter().find(|s| s["source"] == "cbioportal"))
}
fn blocked(reply: &Value, id: &str, reason: &str) -> Result<(), String> {
    notice(reply, id, reason)?;
    if cbioportal(reply)
        .and_then(|s| s.get("notices"))
        .and_then(Value::as_array)
        .map(Vec::len)
        != Some(1)
    {
        return Err(format!(
            "cBioPortal itself must not read as disabled: {reply}"
        ));
    }
    if reply.pointer("/result/study").is_some_and(|v| !v.is_null())
        || reply.pointer("/result/items").is_some()
        || cbioportal(reply).and_then(|s| s.get("reason")) != Some(&json!("disabled"))
        || reply
            .get("next")
            .and_then(Value::as_array)
            .is_some_and(|rows| !rows.is_empty())
    {
        return Err(format!("flagged study was not withheld: {reply}"));
    }
    Ok(())
}
fn catalog_key() -> String {
    key(
        "GET",
        "https://www.cbioportal.org/api/studies?projection=DETAILED",
    )
}
fn key(method: &str, url: &str) -> String {
    let digest = Sha256::digest(format!("{method}\0{url}"));
    let hex: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
    format!("{hex}.json")
}
fn recurrence_recordings(target: &Path, study: &str) -> Result<(), String> {
    let original = crate::runner::launch::fixtures().join("replies/variant/recurrence");
    for source in fs::read_dir(original).map_err(|e| e.to_string())? {
        let source = source.map_err(|e| e.to_string())?;
        if !source.file_type().map_err(|e| e.to_string())?.is_dir() {
            continue;
        }
        let destination = target.join(source.file_name());
        fs::create_dir_all(&destination).map_err(|e| e.to_string())?;
        for file in fs::read_dir(source.path()).map_err(|e| e.to_string())? {
            let file = file.map_err(|e| e.to_string())?;
            let text = fs::read_to_string(file.path()).map_err(|e| e.to_string())?;
            let text = text.replace("msk_impact_2017", study);
            let record: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
            let filename = key(
                record
                    .get("method")
                    .and_then(Value::as_str)
                    .ok_or("method")?,
                record.get("url").and_then(Value::as_str).ok_or("url")?,
            );
            fs::write(destination.join(filename), text).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}
