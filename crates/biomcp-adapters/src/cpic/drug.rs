//! CPIC's ClinPGx accession for one drug name, so a ClinPGx drug search uses a source join ID.
use super::{SPEC, case_insensitive};
use biodata::ClinPgxAccession;
use biomcp_fetch::{Arg, BadReply, Freshness, Input, Leg, Read, Reply, RequestError};
use serde::Deserialize;

#[derive(Deserialize)]
struct Drug {
    clinpgxid: Option<ClinPgxAccession>,
}
#[derive(Deserialize)]
#[serde(transparent)]
struct Drugs(Vec<Drug>);
impl Reply for Drugs {
    fn check(&self) -> Result<(), BadReply> {
        Ok(())
    }
}

/// The accession CPIC records for the one drug its case-insensitive name match finds.
///
/// No row, several rows or a row without an accession return `None`.
pub fn clinpgx_drug(leg: &Leg<'_>, name: &str) -> Result<Option<ClinPgxAccession>, RequestError> {
    let filter = case_insensitive(name);
    let endpoint = SPEC.get("/drug").fresh(Freshness::Days(1));
    let rows = leg
        .call(
            &endpoint,
            Input::Params(&[
                ("select", Arg::Text("clinpgxid")),
                ("name", Arg::Text(&filter)),
                ("limit", Arg::Num(2)),
            ]),
            Read::<Drugs>::json(),
        )?
        .value;
    Ok(match rows.0.as_slice() {
        [only] => only.clinpgxid.clone(),
        _ => None,
    })
}
