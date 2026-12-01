//! Checked discovery pages retain usable rows and disclose refused identities on cache hits.
use crate::runner::{configuration::invoke, gwas_search, network_stub::Stub, transcript, variant};
use libtest_mimic::Trial;
use serde_json::{Value, json};

pub(super) fn trials() -> [Trial; 2] {
    [
        transcript::trial("gwas-search/association-cache-admission", || {
            gwas().map_err(Into::into)
        }),
        transcript::trial("phenotype-identity/monarch-search-cache-admission", || {
            monarch().map_err(Into::into)
        }),
    ]
}

fn gwas() -> Result<(), String> {
    for (accepted, total, expected_requests) in [(0, 0, 1), (0, 3, 2), (2, 3, 1)] {
        check(
            "www.ebi.ac.uk",
            &["search", "gwas", "--pubmed", "17529967"],
            (accepted, total, expected_requests),
            move |request| {
                let path = request.split_whitespace().nth(1).ok_or("request path")?;
                let mut page = gwas_search::body(&format!("https://www.ebi.ac.uk{path}"), 0, total);
                let rows = page
                    .pointer_mut("/_embedded/associations")
                    .and_then(Value::as_array_mut)
                    .ok_or("association fixture")?;
                for row in rows.iter_mut().skip(accepted as usize) {
                    row["association_id"] = json!("malformed");
                }
                Ok(page)
            },
        )?;
    }
    Ok(())
}

fn monarch() -> Result<(), String> {
    for (id, accepted, total, expected_requests) in [
        ("", 0, 0, 1),
        ("HP:malformed", 0, 2, 2),
        ("HP:malformed", 1, 2, 1),
        ("MP:0000001", 1, 2, 2),
    ] {
        check(
            "api-v3.monarchinitiative.org",
            &["search", "phenotype", "seizure"],
            (accepted, total, expected_requests),
            move |_| {
                let items = (0..total)
                    .map(|index| {
                        let id = if index < accepted { "HP:0001250" } else { id };
                        json!({"id": id, "category": "biolink:PhenotypicFeature", "name": "Seizure"})
                    })
                    .collect::<Vec<_>>();
                Ok(json!({ "items": items, "limit": 5, "offset": 0, "total": total }))
            },
        )?;
    }
    Ok(())
}

fn check(
    host: &'static str,
    args: &[&str],
    (accepted, total, expected_requests): (u32, u32, usize),
    body: impl Fn(&str) -> Result<Value, String> + Send + 'static,
) -> Result<(), String> {
    let stub = Stub::for_source(host, "application/json", move |request| {
        body(request).map(|value| value.to_string())
    })?;
    let env = variant::source_environment(&stub)?;
    let status = if accepted == total {
        "complete"
    } else {
        "partial"
    };
    for _ in 0..2 {
        let result = invoke(&env, args.iter().map(|arg| (*arg).to_owned()).collect(), 0)?;
        if result.pointer("/status") != Some(&json!(status))
            || result.pointer("/page/returned") != Some(&json!(accepted))
            || result.pointer("/page/total") != Some(&json!(total))
            || (status == "partial" && result.pointer("/problems/0").is_none())
        {
            return Err(format!(
                "{host}: expected {accepted} of {total} {status}: {result}"
            ));
        }
    }
    let requests = stub.finish()?.len();
    if requests != expected_requests {
        return Err(format!(
            "{host}: {accepted} of {total} accepted, expected {expected_requests} requests, got {requests}"
        ));
    }
    Ok(())
}
