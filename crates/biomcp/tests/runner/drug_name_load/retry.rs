//! Real EMA rows with one constructed MyChem record per search.
use super::super::{
    configuration::invoke,
    launch::{Environment, fixtures},
    network_stub::Stub,
    transcript::trial,
};
use serde_json::{Value, json};
use std::fs;

pub(super) fn trials() -> [libtest_mimic::Trial; 4] {
    [
        trial("drug-name-search/empty-label-application", || {
            application().map_err(Into::into)
        }),
        trial("drug-name-search/empty-ema-joined", || {
            search("Lacetylleucine", 10, Some("EMEA/H/C/006327")).map_err(Into::into)
        }),
        trial("drug-name-search/empty-ema-preferred", || {
            search("Zinc", 1, Some("EMEA/H/C/000535")).map_err(Into::into)
        }),
        trial("drug-name-search/empty-ema-filtered", || {
            search("Ibuprofen", 10, None).map_err(Into::into)
        }),
    ]
}

fn application() -> Result<(), String> {
    let stub = source("Alias-17", "NDA203567")?;
    let env = super::super::variant::source_environment(&stub)?;
    let args = [
        "--disable-sources",
        "drugsfda",
        "search",
        "drug",
        "Alias-17",
        "--source",
        "openfda-label",
    ];
    let reply = invoke(&env, args.into_iter().map(String::from).collect(), 0)?;
    let requests = stub.finish()?;
    if reply.pointer("/page/total") != Some(&json!(1))
        || !requests
            .iter()
            .any(|(_, r)| r.contains("openfda.application_number.exact%3A%22NDA203567%22"))
    {
        return Err(format!("lost Jublia application: {reply}"));
    }
    Ok(())
}

fn source(input: &'static str, preferred: &'static str) -> Result<Stub, String> {
    let file = fixtures().join("replies/drug/ema-retry/ema/1854254ba57f4597bd03970bf3664f62fac42eda059bf0022aaf32367297a317.json");
    let export: Value = serde_json::from_slice(&fs::read(file).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    let label = fixtures().join("replies/drug/ema-retry/openfda-label/248273d04f5acf250731c40c0ad85f39cf5f02a7c063cb7a11cd6e81fec65d11.json");
    let label: Value = serde_json::from_slice(&fs::read(label).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    let record = json!({
        "_id":"KTUFNOKKBVMGRW-UHFFFAOYSA-N","_version":1,
        "unii":{"display_name":preferred,"unii":"ABC1234567","ingredient_type":"INGREDIENT"},
        "chembl":{"pref_name":preferred,"molecule_chembl_id":"CHEMBL941","molecule_type":"Small molecule","molecule_synonyms":[{"molecule_synonym":input}]},
        "drugcentral":{"synonyms":[input,preferred,"Example alternate","DPA"]}
    });
    Stub::for_sources(
        &["www.ema.europa.eu", "mychem.info", "api.fda.gov"],
        |_| "application/json",
        move |request| {
            if request.contains("/en/documents/report/medicines-") {
                return export
                    .pointer("/exchanges/0/body/value")
                    .and_then(Value::as_str)
                    .map(str::to_owned)
                    .ok_or_else(|| "missing medicines".into());
            }
            if request.contains("/drug/label.json?") {
                if request.contains("openfda.application_number.exact%3A%22NDA203567%22") {
                    return label
                        .pointer("/exchanges/0/body/value")
                        .map(Value::to_string)
                        .ok_or_else(|| "missing label".into());
                }
                return Ok(
                    json!({"meta":{"results":{"skip":0,"limit":10,"total":0}},"results":[]})
                        .to_string(),
                );
            }
            if request.contains("/v1/chem/") {
                return Ok(record.to_string());
            }
            if request.contains("/v1/query?") {
                if request.contains(input) && !request.contains("q=chembl.") {
                    return Ok(json!({"total":1,"hits":[record]}).to_string());
                }
                return Ok(json!({"total":0,"hits":[]}).to_string());
            }
            Err(format!("unexpected request: {request}"))
        },
    )
}

fn search(preferred: &'static str, limit: usize, id: Option<&str>) -> Result<(), String> {
    let input = if id.is_some() {
        "Alias-17"
    } else {
        "ibuprofen"
    };
    let stub = source(input, preferred)?;
    let env = Environment::new().map_err(|e| e.to_string())?;
    let ca = env.root().join("ca.pem");
    stub.retain(env.shared_root());
    fs::write(&ca, &stub.certificate).map_err(|e| e.to_string())?;
    env.config(&json!({"proxy":format!("http://{}",stub.address),"ca_bundle":ca,"drug_search_name_limit":limit})).map_err(|e| e.to_string())?;
    let mut args = vec![
        "--disable-sources",
        "openfda-label,drugsfda",
        "search",
        "drug",
        input,
        "--source",
        "ema",
    ];
    if id.is_none() {
        args.extend(["--indication", "narcolepsy"]);
    }
    let reply = invoke(&env, args.into_iter().map(String::from).collect(), 0)?;
    let requests = stub.finish()?;
    if let Some(id) = id {
        if reply.pointer("/result/items/0/id") != Some(&json!(id)) {
            return Err(format!("lost {preferred}: {reply}"));
        }
    } else if reply.pointer("/page/total") != Some(&json!(0))
        || requests
            .iter()
            .any(|(_, r)| r.contains("Example%20alternate") || r.contains("DPA"))
    {
        return Err(format!(
            "filtered search repeated name lookup: {requests:?} {reply}"
        ));
    }
    Ok(())
}
