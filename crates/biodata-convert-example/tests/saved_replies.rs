//! A program that is not BioMCP turns a saved source reply into its BioData record by calling one
//! public function, with no network and no BioMCP settings.
use biomcp_adapters::{ctgov, faers, maude, mydisease, nci, ols, orphadata, pubmed};
use serde_json::{Value, json};
use std::path::Path;

type Failure = Box<dyn std::error::Error>;

/// The source's own reply body, unwrapped from BioMCP's recorded exchange.
fn reply(path: &str) -> Result<Vec<u8>, Failure> {
    let file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/replies")
        .join(path);
    let record: Value = serde_json::from_slice(&std::fs::read(&file)?)?;
    Ok(match record.pointer("/exchanges/0/body/value") {
        Some(Value::String(text)) => text.clone().into_bytes(),
        Some(value) => serde_json::to_vec(value)?,
        None => return Err(format!("{path}: no recorded body").into()),
    })
}

fn record(value: impl serde::Serialize) -> Result<Value, Failure> {
    Ok(serde_json::to_value(value)?)
}

#[test]
fn clinicaltrials_gov_study_becomes_a_trial_protocol() {
    let trial: biodata::TrialProtocol = ctgov::to_trial(&reply(
        "trial/arm-projection/ctgov/4432633850da6d9867496f3b30aabd5cf67858757e3c73e8d0db69e16a66e381.json",
    ).unwrap())
    .unwrap();
    let trial = record(trial).unwrap();
    assert_eq!(
        trial["id"],
        json!({"namespace": "nct", "id": "NCT09999999"}),
        "{trial:#}"
    );
    assert_eq!(trial["status"], "RECRUITING", "{trial:#}");
    assert!(
        trial["title"]
            .as_str()
            .unwrap()
            .starts_with("A Study to Compare Sacituzumab"),
        "{trial:#}"
    );
}

#[test]
fn nci_trial_becomes_a_trial_protocol() {
    let trial: biodata::TrialProtocol = nci::to_trial(&reply(
        "trial/nci/get/nci/0ff7f0680eaac3c3449fdeaf1991cb1d45fc79a573dd082b98072969924be141.json",
    ).unwrap())
    .unwrap();
    let trial = record(trial).unwrap();
    assert_eq!(
        trial["id"],
        json!({"namespace": "nci", "id": "NCI-2021-12653"}),
        "{trial:#}"
    );
    assert_eq!(trial["secondary_ids"][0]["id"], "NCT05136196", "{trial:#}");
    assert_eq!(trial["status"], "Active", "{trial:#}");
    assert_eq!(trial["phases"], json!(["II"]), "{trial:#}");
}

#[test]
fn faers_page_becomes_faers_reports() {
    let reports: Vec<biodata::FaersReport> = faers::to_reports(&reply(
        "adverse-event/faers-code-words/faers/30b19aed3f51c9829206f1f59fbaf4b2911ee722bb76b728a6f8e82107577339.json",
    ).unwrap())
    .unwrap();
    let reports = record(reports).unwrap();
    assert_eq!(reports.as_array().unwrap().len(), 1, "{reports:#}");
    assert_eq!(reports[0]["report_id"], "101", "{reports:#}");
}

#[test]
fn maude_page_becomes_maude_reports() {
    let reports: Vec<biodata::MaudeReport> = maude::to_reports(&reply(
        "adverse-event/adapter-values/maude/maude/e319837454cf0af469c2eb3fb559e4e98e60ed6a9b2b5736910294030d025ade.json",
    ).unwrap())
    .unwrap();
    let reports = record(reports).unwrap();
    assert_eq!(reports.as_array().unwrap().len(), 1, "{reports:#}");
    assert_eq!(reports[0]["report_id"], "160", "{reports:#}");
}

#[test]
fn mydisease_record_becomes_a_disease() {
    let disease: biodata::Disease = mydisease::to_disease(&reply(
        "disease/native-mydisease/mydisease/a42bcd0787354a28a9b9d27d7066eb4f1c17ab3d945137b7f44ce5a9271dc35d.json",
    ).unwrap())
    .unwrap();
    let disease = record(disease).unwrap();
    assert_eq!(
        disease["concept"],
        json!({"id": "MONDO:0007254", "label": "breast cancer"}),
        "{disease:#}"
    );
    assert_eq!(disease["attribution"]["source"], "mydisease", "{disease:#}");
}

#[test]
fn ols_term_becomes_a_disease() {
    let disease: biodata::Disease = ols::to_disease(&reply(
        "disease/monarch-obsolete/ols/9a4c9a6f30d920a936d2717ed07a75c5a091e15845190bd1381b7c5af40ce77c.json",
    ).unwrap())
    .unwrap();
    let disease = record(disease).unwrap();
    assert_eq!(disease["concept"]["id"], "MONDO:0020668", "{disease:#}");
    assert_eq!(disease["obsolete"], true, "{disease:#}");
    assert_eq!(
        disease["replaced_by"],
        json!(["MONDO:0010047"]),
        "{disease:#}"
    );
}

#[test]
fn orphadata_product_becomes_diseases() {
    let diseases: Vec<biodata::Disease> = orphadata::to_diseases(&reply(
        "disease/orphanet-id/orphadata/c838308fd63b321859536b19354d76c887fbfcb204a56e70ea5b1754c7b27318.json",
    ).unwrap())
    .unwrap();
    let diseases = record(diseases).unwrap();
    assert_eq!(
        diseases[0]["concept"],
        json!({"id": "ORPHA:115", "label": "Synthetic disorder"}),
        "{diseases:#}"
    );
    assert_eq!(
        diseases[0]["attribution"]["version"], "synthetic-1",
        "{diseases:#}"
    );
}

#[test]
fn pubmed_efetch_becomes_articles() {
    let articles: Vec<biodata::Article> = pubmed::to_articles(&reply(
        "article/get/synthetic-readable/pubmed/6663f154ed59cff1ac31cb7b27e5aa58d60d5584d1cf13bce563f11bd942d701.json",
    ).unwrap())
    .unwrap();
    let articles = record(articles).unwrap();
    assert_eq!(articles[0]["pmid"], "39214094", "{articles:#}");
    assert_eq!(
        articles[0]["title"], "Synthetic readable record.",
        "{articles:#}"
    );
}

#[test]
fn a_reply_from_another_source_is_an_error_not_a_record() {
    let study = reply(
        "trial/arm-projection/ctgov/4432633850da6d9867496f3b30aabd5cf67858757e3c73e8d0db69e16a66e381.json",
    )
    .unwrap();
    assert!(
        pubmed::to_articles(&study).is_err(),
        "JSON is not a PubMed EFetch set"
    );
    assert!(
        mydisease::to_disease(b"{}").is_err(),
        "an empty object names no disease"
    );
}

#[test]
fn an_openfda_page_short_of_its_reported_window_is_an_error() {
    let short = |path: &str, total: u64, limit: u64| {
        let mut page: Value = serde_json::from_slice(&reply(path).unwrap()).unwrap();
        page["meta"]["results"]["total"] = json!(total);
        page["meta"]["results"]["limit"] = json!(limit);
        serde_json::to_vec(&page).unwrap()
    };
    let faers = short(
        "adverse-event/faers-code-words/faers/30b19aed3f51c9829206f1f59fbaf4b2911ee722bb76b728a6f8e82107577339.json",
        2,
        5,
    );
    assert!(
        faers::to_reports(&faers).is_err(),
        "one FAERS row of two reported"
    );
    let maude = short(
        "adverse-event/adapter-values/maude/maude/e319837454cf0af469c2eb3fb559e4e98e60ed6a9b2b5736910294030d025ade.json",
        2,
        2,
    );
    assert!(
        maude::to_reports(&maude).is_err(),
        "one MAUDE row of two reported"
    );
}
