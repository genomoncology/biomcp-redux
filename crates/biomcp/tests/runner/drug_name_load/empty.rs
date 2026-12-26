//! A widened miss must not start another MyChem lookup for each stated spelling.
use super::super::{
    configuration::{cached, invoke},
    launch::{Environment, fixtures},
    network_stub::Stub,
    transcript::trial,
    variant::source_environment,
};
use serde_json::{Value, json};
use std::fs;

pub(super) fn trials() -> [libtest_mimic::Trial; 3] {
    [
        trial("drug-name-search/empty-ema-reads", || {
            reads().map_err(Into::into)
        }),
        trial("drug-name-search/empty-ema-partial", || {
            partial("ema", "drug/search-unfinished-names").map_err(Into::into)
        }),
        trial("drug-name-search/empty-recall-partial", || {
            partial("fda-drug-recall", "drug/recall-empty").map_err(Into::into)
        }),
    ]
}

fn partial(source: &str, capture: &str) -> Result<(), String> {
    let env = Environment::new().map_err(|e| e.to_string())?;
    let cache = env.root().join("case");
    let replay = fixtures().join("replies").join(capture);
    if source == "ema" {
        invoke(&env, cached(&["sync", "ema"], &cache, Some(&replay)), 0)?;
    }
    let args = [
        "--disable-sources",
        "mychem,openfda-label,chembl",
        "search",
        "drug",
        "missing",
        "--source",
        source,
    ];
    let reply = invoke(&env, cached(&args, &cache, Some(&replay)), 0)?;
    let zero = json!(0);
    if reply.get("status") != Some(&json!("partial"))
        || reply.get("page").is_some()
        || reply.pointer("/result/items") != Some(&json!([]))
        || reply.pointer("/result/total") != (source != "ema").then_some(&zero)
    {
        return Err(format!("unfinished empty {source} search: {reply}"));
    }
    Ok(())
}

fn reads() -> Result<(), String> {
    // Recorded MyChem replies reduced to the matching structure and its naming fields.
    // Serve the same EMA export as the parallel brand case. Any extra phrase read
    // receives an empty page so the counter also sees later aliases.
    let mut routes = Vec::new();
    for folder in ["ema-flags-and-disease/ema", "ema-valproic-acid/mychem"] {
        let root = fixtures().join("replies/drug").join(folder);
        for file in fs::read_dir(root).map_err(|e| e.to_string())? {
            let bytes =
                fs::read(file.map_err(|e| e.to_string())?.path()).map_err(|e| e.to_string())?;
            let record: Value = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
            let url =
                url::Url::parse(record["url"].as_str().ok_or("URL")?).map_err(|e| e.to_string())?;
            let value = record.pointer("/exchanges/0/body/value").ok_or("body")?;
            let body = value
                .as_str()
                .map_or_else(|| value.to_string(), str::to_owned);
            // The disabled sources change the projected fields, not the name queried.
            let target = &url[url::Position::BeforePath..];
            let path = target.split("%20OR%20").next().ok_or("query")?;
            let path = path.split("fields=").next().ok_or("request path")?;
            routes.push((path.to_owned(), body));
        }
    }
    let stub = Stub::for_sources(
        &["www.ema.europa.eu", "mychem.info"],
        |_| "application/json",
        move |request| {
            if let Some((_, body)) = routes.iter().find(|(path, _)| request.contains(path)) {
                return Ok(body.clone());
            }
            if request.contains("/v1/query?") {
                return Ok(json!({"total":0,"hits":[]}).to_string());
            }
            Err(format!("unexpected request: {request}"))
        },
    )?;
    let env = source_environment(&stub)?;
    let args = [
        "--disable-sources",
        "openfda-label,chembl,drugsfda",
        "search",
        "drug",
        "valproic acid",
        "--source",
        "ema",
    ];
    let reply = invoke(&env, args.into_iter().map(String::from).collect(), 0)?;
    let requests = stub.finish()?;
    let count = requests.iter().filter(|(_, r)| r.contains("/v1/")).count();
    // One scoped phrase, one record and one free-text read for the typed name.
    if count != 3
        || reply.get("status") != Some(&json!("complete"))
        || reply.pointer("/page/total") != Some(&json!(0))
        || !reply["sources"][0]["notices"]
            .as_array()
            .is_some_and(|notes| {
                notes.iter().any(|note| {
                    note["names"]
                        .as_array()
                        .is_some_and(|names| names.len() > 10)
                })
            })
    {
        return Err(format!(
            "{count} MyChem requests for a widened EMA miss: {reply}"
        ));
    }
    Ok(())
}
