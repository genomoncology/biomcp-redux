//! Every gene-taking search command and source handles gene numbers without sending raw numbers
//! as search words or mislabeling Ensembl IDs as another letter case (1727).
use super::{
    launch::Environment,
    network_stub::{self, Stub},
};
use crate::runner::transcript::trial;
use libtest_mimic::Trial;
use serde_json::{Value, json};
use std::{collections::BTreeSet, sync::mpsc};

pub(super) fn trials() -> Vec<Trial> {
    vec![trial(
        "gene-search/all-gene-searches-handle-numbers",
        || sweep().map_err(Into::into),
    )]
}

const KRAS_NUMBERS: [&str; 3] = ["HGNC:6407", "ENSG00000133703", "3845"];

fn sweep() -> Result<(), String> {
    let hosts = declared_hosts()?;
    let host_refs: Vec<&str> = hosts.iter().map(String::as_str).collect();
    let (tx, rx) = mpsc::channel::<String>();
    let stub = Stub::for_sources(&host_refs, content_type, move |request| {
        let _ = tx.send(request.to_owned());
        stub_reply(request)
    })?;
    let schema_env = Environment::new().map_err(|e| e.to_string())?;
    let commands = discover_gene_searches(&schema_env)?;
    let mut executed = BTreeSet::new();
    let mut failures = Vec::new();
    for command in &commands {
        let sources: Vec<Option<&str>> = if command.sources.is_empty() {
            vec![None]
        } else {
            command.sources.iter().map(|s| Some(s.as_str())).collect()
        };
        for source in sources {
            check_target(&stub, &rx, command, source, &mut executed, &mut failures)?;
        }
    }
    let _ = stub.finish()?;
    check_required_coverage(&executed, &mut failures);
    if failures.is_empty() {
        Ok(())
    } else {
        Err(failures.join("\n"))
    }
}

fn check_target(
    stub: &Stub,
    rx: &mpsc::Receiver<String>,
    command: &GeneSearchCommand,
    source: Option<&str>,
    executed: &mut BTreeSet<String>,
    failures: &mut Vec<String>,
) -> Result<(), String> {
    let label = match source {
        Some(src) => format!("search {} --source {src}", command.entity),
        None => format!("search {}", command.entity),
    };
    let mut accepts_hgnc_id = false;
    for number in KRAS_NUMBERS {
        let (exit, reply, non_hgnc) = run_one(stub, rx, command, source, number, false)?;
        if exit != 2 {
            executed.insert(label.clone());
            if number == "HGNC:6407" {
                accepts_hgnc_id = true;
            }
            check_number_requests(&label, number, &non_hgnc, failures);
            if number == "ENSG00000133703" {
                check_ensembl_notice(&label, &reply, failures);
            }
        } else if !non_hgnc.is_empty() {
            failures.push(format!(
                "{label} --gene {number}: usage refusal still sent outbound requests: {non_hgnc:?}"
            ));
        }
    }
    if accepts_hgnc_id {
        let (exit, reply, non_hgnc) = run_one(stub, rx, command, source, "HGNC:6407", true)?;
        if !non_hgnc.is_empty() {
            failures.push(format!(
                "{label} (disabled HGNC): searched provider despite disabled HGNC: {non_hgnc:?}"
            ));
        }
        if exit == 0 && reply.get("status").and_then(Value::as_str) == Some("complete") {
            failures.push(format!(
                "{label} (disabled HGNC): answered complete instead of failed/partial: {reply}"
            ));
        }
    }
    Ok(())
}

fn check_required_coverage(executed: &BTreeSet<String>, failures: &mut Vec<String>) {
    for required in [
        "search article --source pubmed",
        "search article --source europepmc",
        "search article --source litsense",
        "search article --source semantic-scholar",
        "search article --source pubtator",
        "search article --source litvar",
        "search cell-line",
        "search trial --source ctgov",
        "search pathway --source reactome",
        "search protein",
        "search gwas",
        "search pgx --source cpic",
        "search variant --source clinvar",
    ] {
        if !executed.contains(required) {
            failures.push(format!(
                "sweep did not execute expected gene search {required}; executed={executed:?}"
            ));
        }
    }
}

struct GeneSearchCommand {
    entity: String,
    sources: Vec<String>,
    has_exact_term: bool,
    has_no_access_lookup: bool,
    has_variant: bool,
    has_protein: bool,
}

fn discover_gene_searches(env: &Environment) -> Result<Vec<GeneSearchCommand>, String> {
    let mut found = Vec::new();
    for (verb, entity, schema_id) in biomcp_types::command_paths() {
        if verb != "search" {
            continue;
        }
        let (exit, reply) = run_cli(env, &["schema", schema_id])?;
        if exit != 0 {
            return Err(format!("schema {schema_id} failed ({exit}): {reply}"));
        }
        let Some(properties) = reply.get("properties").and_then(Value::as_object) else {
            continue;
        };
        if !properties.contains_key("gene") {
            continue;
        }
        let sources = properties
            .get("source")
            .map(|node| enum_values(&reply, node))
            .unwrap_or_default();
        found.push(GeneSearchCommand {
            entity: entity.to_owned(),
            sources,
            has_exact_term: properties.contains_key("exact_term"),
            has_no_access_lookup: properties.contains_key("no_access_lookup"),
            has_variant: properties.contains_key("variant"),
            has_protein: properties.contains_key("protein"),
        });
    }
    if found.len() < 9 {
        return Err(format!(
            "expected at least 9 gene-taking search commands, discovered {}",
            found.len()
        ));
    }
    Ok(found)
}

fn enum_values(root: &Value, node: &Value) -> Vec<String> {
    if let Some(reference) = node.get("$ref").and_then(Value::as_str)
        && let Some(pointer) = reference.strip_prefix('#')
        && let Some(target) = root.pointer(pointer)
    {
        return enum_values(root, target);
    }
    if let Some(values) = node.get("enum").and_then(Value::as_array) {
        return values
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect();
    }
    if let Some(items) = node.get("items") {
        return enum_values(root, items);
    }
    if let Some(any_of) = node.get("anyOf").and_then(Value::as_array) {
        for branch in any_of {
            let values = enum_values(root, branch);
            if !values.is_empty() {
                return values;
            }
        }
    }
    Vec::new()
}

fn declared_hosts() -> Result<Vec<String>, String> {
    let mut hosts = BTreeSet::new();
    for spec in biomcp_query::sources::requests() {
        if !spec.base.is_empty() {
            let parsed = url::Url::parse(spec.base).map_err(|e| e.to_string())?;
            if let Some(host) = parsed.host_str() {
                hosts.insert(host.to_owned());
            }
        }
        if let biomcp_fetch::Destinations::Additional(extra) = spec.destinations {
            for origin in extra {
                let parsed = url::Url::parse(origin).map_err(|e| e.to_string())?;
                if let Some(host) = parsed.host_str() {
                    hosts.insert(host.to_owned());
                }
            }
        }
    }
    Ok(hosts.into_iter().collect())
}

fn environment(stub: &Stub) -> Result<Environment, String> {
    let env = Environment::new().map_err(|e| e.to_string())?;
    let cert = env.root().join("ca.pem");
    std::fs::write(&cert, &stub.certificate).map_err(|e| e.to_string())?;
    env.config(&json!({"ca_bundle": cert, "proxy": format!("http://{}", stub.address)}))
        .map_err(|e| e.to_string())?;
    Ok(env)
}

fn run_cli(env: &Environment, args: &[&str]) -> Result<(i32, Value), String> {
    let owned: Vec<String> = args.iter().map(|s| (*s).to_owned()).collect();
    let output = env
        .command(env!("CARGO_BIN_EXE_biomcp"), &owned)
        .output()
        .map_err(|e| e.to_string())?;
    let exit = output.status.code().unwrap_or(-1);
    let reply: Value = serde_json::from_slice(&output.stdout).map_err(|e| {
        format!(
            "{args:?}: invalid JSON (exit {exit}): {e}; stderr={}",
            String::from_utf8_lossy(&output.stderr)
        )
    })?;
    Ok((exit, reply))
}

fn run_one(
    stub: &Stub,
    rx: &mpsc::Receiver<String>,
    command: &GeneSearchCommand,
    source: Option<&str>,
    gene: &str,
    disable_hgnc: bool,
) -> Result<(i32, Value, Vec<String>), String> {
    while rx.try_recv().is_ok() {}
    let env = environment(stub)?;
    let mut args = vec!["search", command.entity.as_str(), "--gene", gene];
    if let Some(src) = source {
        args.extend(["--source", src]);
    }
    if command.has_exact_term {
        args.push("--exact-term");
    }
    if command.has_no_access_lookup {
        args.push("--no-access-lookup");
    }
    if disable_hgnc {
        args.extend(["--disable-sources", "hgnc"]);
    }
    let (mut exit, mut reply) = run_cli(&env, &args)?;
    if exit == 2
        && command.has_variant
        && reply.pointer("/error/option").and_then(Value::as_str) == Some("--variant")
    {
        args.extend(["--variant", "G12D"]);
        let retried = run_cli(&env, &args)?;
        exit = retried.0;
        reply = retried.1;
    } else if exit == 2
        && command.has_protein
        && source == Some("myvariant")
        && reply.pointer("/error/option").and_then(Value::as_str) == Some("--gene")
    {
        args.extend(["--protein", "G12D"]);
        let retried = run_cli(&env, &args)?;
        exit = retried.0;
        reply = retried.1;
    }
    let non_hgnc = rx
        .try_iter()
        .filter(|request| !is_hgnc_request(request))
        .collect();
    Ok((exit, reply, non_hgnc))
}

fn is_hgnc_request(request: &str) -> bool {
    request.lines().any(|line| {
        line.to_ascii_lowercase()
            .starts_with("host: storage.googleapis.com")
    })
}

fn check_number_requests(
    label: &str,
    number: &str,
    requests: &[String],
    failures: &mut Vec<String>,
) {
    for request in requests {
        let line = request.lines().next().unwrap_or("");
        let lower = line.to_ascii_lowercase();
        let leaked = match number {
            // Cellosaurus prints HGNC's number beside each variant, so it is asked by it (1741).
            "HGNC:6407" => {
                (lower.contains("hgnc:6407") || lower.contains("hgnc%3a6407"))
                    && !line.contains("/search/cell-line?q=var%3A%22HGNC%3A6407%22&")
            }
            "ENSG00000133703" => {
                lower.contains("ensg00000133703")
                    && !line.contains("/mapping/Ensembl/ENSG00000133703/")
            }
            "3845" => {
                line.contains("3845")
                    && !line.contains("%40GENE_3845")
                    && !line.contains("@GENE_3845")
            }
            _ => false,
        };
        if leaked {
            failures.push(format!(
                "{label} --gene {number}: sent raw gene number: {line}"
            ));
        }
    }
}

fn check_ensembl_notice(label: &str, reply: &Value, failures: &mut Vec<String>) {
    let sources = reply
        .get("sources")
        .and_then(Value::as_array)
        .into_iter()
        .flatten();
    for source in sources {
        let is_hgnc = source.get("source").and_then(Value::as_str) == Some("hgnc");
        let notices = source
            .get("notices")
            .and_then(Value::as_array)
            .into_iter()
            .flatten();
        for notice in notices {
            let Some(message) = notice.get("message").and_then(Value::as_str) else {
                continue;
            };
            if message.contains("another letter case") {
                failures.push(format!(
                    "{label} --gene ENSG00000133703: mislabeled Ensembl ID as letter case: {message}"
                ));
            }
            if is_hgnc
                && message.contains("ENSG00000133703")
                && !message.contains("Ensembl gene ID")
            {
                failures.push(format!(
                    "{label} --gene ENSG00000133703: HGNC notice did not name Ensembl gene ID: {message}"
                ));
            }
        }
    }
}

fn content_type(request: &str) -> &'static str {
    if request.contains("hgnc/") {
        "text/tab-separated-values"
    } else if request.contains("format=txt") {
        "text/plain"
    } else {
        "application/json"
    }
}

fn stub_reply(request: &str) -> Result<String, String> {
    if request.contains("hgnc/") {
        return network_stub::body(request.contains("withdrawn.txt"));
    }
    if request.contains("/release-info") {
        return Ok(
            r#"{"Cellosaurus":{"header":{"release":{"version":"50","updated":"2026-01-01"}}}}"#
                .into(),
        );
    }
    if request.contains("/search/cell-line") && request.contains("format=txt") {
        let query = request
            .split("q=")
            .nth(1)
            .and_then(|rest| rest.split('&').next())
            .map(|q| {
                url::form_urlencoded::parse(format!("q={q}").as_bytes())
                    .next()
                    .map(|(_, v)| v.into_owned())
                    .unwrap_or_default()
            })
            .unwrap_or_default();
        return Ok(format!("## query.q: {query}\n## response.numFound: 0\n"));
    }
    if request.contains("/search/cell-line") {
        return Ok(r#"{"Cellosaurus":{"cell-line-list":[]}}"#.into());
    }
    if request.contains("esearch.fcgi") {
        return Ok(
            r#"{"header":{"type":"esearch","version":"0.3"},"esearchresult":{"count":"0","retmax":"0","retstart":"0","idlist":[],"translationset":[],"querytranslation":""}}"#
                .into(),
        );
    }
    if request.contains("/europepmc/") {
        return Ok(r#"{"hitCount":0,"resultList":{"result":[]}}"#.into());
    }
    if request.contains("/litvar2-api/variant/autocomplete/") {
        return Ok(
            r#"[{"_id":"litvar@rs121913529##","rsid":"rs121913529","name":"p.G12D","gene":["KRAS"],"pmids_count":0}]"#
                .into(),
        );
    }
    if request.contains("/litvar2-api/variant/get") {
        return Ok(r#"{"pmids":[],"pmids_count":0}"#.into());
    }
    if request.contains("/litsense2-api/") {
        return Ok("[]".into());
    }
    if request.contains("/pubtator3-api/") {
        return Ok(
            r#"{"results":[],"count":0,"current":1,"total_pages":1,"page_size":100}"#.into(),
        );
    }
    if request.contains("/graph/v1/paper/search") {
        return Ok(r#"{"total":0,"data":[]}"#.into());
    }
    if request.contains("/api/v2/studies") {
        return Ok(r#"{"studies":[],"totalCount":0}"#.into());
    }
    if request.contains("/ContentService/data/mapping/") {
        return Ok("[]".into());
    }
    if request.contains("/uniprotkb/search") {
        return Ok(r#"{"results":[]}"#.into());
    }
    if request.contains("/gwas/rest/api/") {
        return Ok(r#"{"_embedded":{"associations":[]},"page":{"size":0,"totalElements":0,"totalPages":0,"number":0}}"#.into());
    }
    if request.contains("pair_view") || request.contains("gene?select=") {
        return Ok("[]".into());
    }
    if request.contains("/v1/query") {
        return Ok(r#"{"total":0,"hits":[]}"#.into());
    }
    Ok("{}".into())
}
