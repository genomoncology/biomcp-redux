//! Turn one saved source reply into its BioData record and print it as JSON.
//!
//! Usage: `biodata-convert-example SOURCE FILE`, where SOURCE is one of `ctgov`, `nci`, `faers`,
//! `maude`, `mydisease`, `ols`, `orphadata` or `pubmed`, and FILE holds the source's reply body.
use biomcp_adapters::{ConvertError, ctgov, faers, maude, mydisease, nci, ols, orphadata, pubmed};
use std::io::Write as _;
use std::process::ExitCode;

fn convert(source: &str, reply: &[u8]) -> Result<serde_json::Value, String> {
    fn json<T: serde::Serialize>(
        value: Result<T, ConvertError>,
    ) -> Result<serde_json::Value, String> {
        serde_json::to_value(value.map_err(|error| error.to_string())?).map_err(|e| e.to_string())
    }
    match source {
        "ctgov" => json(ctgov::to_trial(reply)),
        "nci" => json(nci::to_trial(reply)),
        "faers" => json(faers::to_reports(reply)),
        "maude" => json(maude::to_reports(reply)),
        "mydisease" => json(mydisease::to_disease(reply)),
        "ols" => json(ols::to_disease(reply)),
        "orphadata" => json(orphadata::to_diseases(reply)),
        "pubmed" => json(pubmed::to_articles(reply)),
        other => Err(format!("unknown source {other}")),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [source, path] = args.as_slice() else {
        let _ = writeln!(
            std::io::stderr(),
            "usage: biodata-convert-example SOURCE FILE"
        );
        return ExitCode::FAILURE;
    };
    let result = std::fs::read(path)
        .map_err(|error| format!("{path}: {error}"))
        .and_then(|reply| convert(source, &reply));
    match result {
        Ok(record) => {
            let _ = writeln!(std::io::stdout(), "{record:#}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            let _ = writeln!(std::io::stderr(), "{source}: {error}");
            ExitCode::FAILURE
        }
    }
}
