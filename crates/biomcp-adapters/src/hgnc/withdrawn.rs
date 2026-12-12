//! HGNC's withdrawn-symbols file: one row per withdrawn record, and its public conversion.
use crate::Mapped;
use biodata::{GeneSymbol, HgncId, WithdrawnGene};
#[cfg(feature = "fetch")]
use biomcp_fetch::{Keys, Row};
use biomcp_types::Source;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub(super) struct Withdrawn {
    #[serde(rename = "HGNC_ID")]
    pub hgnc_id: Option<String>,
    #[serde(rename = "STATUS")]
    pub status: Option<String>,
    #[serde(rename = "WITHDRAWN_SYMBOL")]
    pub symbol: Option<String>,
    #[serde(rename = "MERGED_INTO_REPORT(S) (i.e HGNC_ID|SYMBOL|STATUS)")]
    pub merged: Option<String>,
}
#[cfg(feature = "fetch")]
impl Row for Withdrawn {
    fn keys(&self) -> Keys {
        super::raw::identity(cell(self.hgnc_id.as_deref()), cell(self.symbol.as_deref()))
    }
}

fn cell(value: Option<&str>) -> &str {
    value.unwrap_or("")
}

/// Turn a saved HGNC withdrawn-symbols file (`/withdrawn.txt`, TSV) into BioData withdrawn
/// records, in file order, with no network. Each keeps every merge destination the file
/// names; a row without its HGNC identity, symbol or one of the file's two statuses is left out,
/// as BioMCP leaves it out.
pub fn to_withdrawn(reply: &[u8]) -> Result<Vec<WithdrawnGene>, crate::ConvertError> {
    let lines = biomcp_decode::table::tsv(reply).map_err(|_| crate::ConvertError::Decode)?;
    Ok(map(crate::convert::rows::<Withdrawn>(lines)?).value)
}

/// Map withdrawn rows, refusing a row that lacks its identity, symbol or status.
pub(super) fn map(rows: Vec<Withdrawn>) -> Mapped<Vec<WithdrawnGene>> {
    let mut problems = Vec::new();
    let mut refusals = crate::Refusal::None;
    let value = rows
        .into_iter()
        .filter_map(|row| {
            let id = cell(row.hgnc_id.as_deref()).parse::<HgncId>().ok();
            let mut f = crate::mapped::Problems {
                source: Source::Hgnc,
                record: id.and_then(crate::mapped::record),
                list: Vec::new(),
            };
            let id = f.required("hgnc_id", id);
            let symbol = f.required("symbol", GeneSymbol::new(cell(row.symbol.as_deref())).ok());
            let hgnc_status = f.required(
                "hgnc_status",
                match cell(row.status.as_deref()) {
                    "Entry Withdrawn" => Some(biodata::HgncStatus::EntryWithdrawn),
                    "Merged/Split" => Some(biodata::HgncStatus::MergedSplit),
                    _ => None,
                },
            );
            let merged_into = merged_into(cell(row.merged.as_deref()), &mut f);
            problems.extend(f.list);
            let (Some(hgnc_id), Some(symbol), Some(hgnc_status)) = (id, symbol, hgnc_status) else {
                refusals = crate::Refusal::Refused;
                return None;
            };
            Some(WithdrawnGene {
                hgnc_id,
                symbol,
                hgnc_status,
                merged_into: merged_into.into(),
            })
        })
        .collect();
    Mapped {
        refusals,
        value,
        problems,
    }
}

/// The HGNC identities a merge-destination cell names, each `HGNC_ID|SYMBOL|STATUS`.
fn merged_into(cell: &str, f: &mut crate::mapped::Problems) -> Vec<HgncId> {
    if cell.is_empty() {
        return Vec::new();
    }
    cell.split(", ")
        .filter_map(|part| {
            let id = part
                .split('|')
                .next()
                .and_then(|id| id.parse::<HgncId>().ok());
            f.required("merged_into", id)
        })
        .collect()
}
