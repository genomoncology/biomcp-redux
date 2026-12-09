//! The records ClinVar files under a gene and a variant name in another form, such as MTHFR
//! C677T, CFTR F508del or DPYD*2A, by ClinVar's own name index and the other names its
//! submitters gave each allele. Nothing is translated: a name ClinVar does not carry finds nothing.
//! <https://www.ncbi.nlm.nih.gov/clinvar/docs/help/#variant_name>
use super::SPEC;
use super::gene_reply::{Search, VariationSummary, summaries};
use crate::Mapped;
use biodata::{ClinVarVariationId, GeneSymbol, Variant, VariantId};
use biomcp_fetch::{Arg, Endpoint, Freshness, Input, Leg, Read, RequestError};
use biomcp_types::{Source, SourceRecord, VariantHeader};

const SEARCH: Endpoint = SPEC.get("/esearch.fcgi").fresh(Freshness::Days(1));
/// Records read per search; more than this many single-allele matches only offers the first.
const READ: u64 = 20;
/// Candidates offered when the name does not settle one allele.
pub const CANDIDATES: usize = 5;

/// How ClinVar matched the name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NameMatch {
    /// One single-allele record carries the name in ClinVar's variant-name index.
    Named,
    /// Several records, or only ClinVar's whole-record text search, match it.
    Candidates,
}

/// The records found for one gene and name.
#[derive(Debug)]
pub struct Names {
    /// How the name matched; meaningless when `rows` is empty.
    pub matched: NameMatch,
    /// Single-allele records in ClinVar's order, at most [`CANDIDATES`].
    pub rows: Mapped<Vec<VariantHeader>>,
}

/// Search ClinVar's variant-name index for the gene and name, then its whole-record text when
/// the index holds none; keep single-allele records, and prefer those whose submitted other
/// names include the name exactly.
pub fn names(leg: &Leg<'_>, gene: &GeneSymbol, name: &str) -> Result<Names, RequestError> {
    if name.contains('"') {
        return Ok(Names {
            matched: NameMatch::Candidates,
            rows: Mapped {
                value: Vec::new(),
                problems: Vec::new(),
                refusals: crate::Refusal::None,
            },
        });
    }
    let mut indexed = true;
    let mut ids = search(leg, &format!("{gene}[gene] AND \"{name}\"[VRNM]"))?;
    if ids.is_empty() {
        indexed = false;
        ids = search(
            leg,
            &format!("{gene}[gene] AND \"{name}\"[ALL] AND \"single gene\"[prop]"),
        )?;
    }
    let found = summaries(leg, &ids)?;
    let single: Vec<_> = ids
        .iter()
        .filter_map(|id| found.get(id.as_ref()).map(|row| (id, row)))
        .filter(|(_, row)| row.variation_set.len() == 1)
        .collect();
    let bare = name.strip_prefix("p.").unwrap_or(name);
    let carries = |row: &&(&Box<str>, &VariationSummary)| {
        row.1.variation_set.iter().any(|member| {
            member.aliases.iter().any(|alias| {
                alias.eq_ignore_ascii_case(name) || alias.eq_ignore_ascii_case(bare)
            })
        })
    };
    let exact: Vec<_> = single.iter().filter(carries).copied().collect();
    let matched = if indexed && (exact.len() == 1 || (exact.is_empty() && single.len() == 1)) {
        NameMatch::Named
    } else {
        NameMatch::Candidates
    };
    let chosen = if exact.is_empty() { single } else { exact };
    Ok(Names {
        matched,
        rows: rows(chosen.into_iter().take(CANDIDATES)),
    })
}

fn search(leg: &Leg<'_>, term: &str) -> Result<Vec<Box<str>>, RequestError> {
    let reply = leg.call(
        &SEARCH,
        Input::Params(&[
            ("db", Arg::Text("clinvar")),
            ("term", Arg::Text(term)),
            ("retmode", Arg::Text("json")),
            ("retmax", Arg::Num(READ)),
            ("tool", Arg::Text("biomcp")),
        ]),
        Read::<Search>::json(),
    )?;
    let ids = reply
        .value
        .esearchresult
        .ids()
        .map_err(|_| biomcp_fetch::bad_reply(Source::ClinVar, Some(200)))?;
    Ok(ids.into_iter().map(|id| id.to_string().into()).collect())
}

fn rows<'a>(
    chosen: impl Iterator<Item = (&'a Box<str>, &'a VariationSummary)>,
) -> Mapped<Vec<VariantHeader>> {
    let mut problems = crate::mapped::Problems {
        source: Source::ClinVar,
        record: None,
        list: Vec::new(),
    };
    let mut refusals = crate::Refusal::None;
    let mut value = Vec::new();
    for (id, summary) in chosen {
        let Ok(identity) = format!("clinvar:{id}").parse::<ClinVarVariationId>() else {
            refusals = crate::Refusal::Refused;
            continue;
        };
        let Some(record_id) = problems.optional(
            "accession",
            Some(biodata::Text::new(&summary.accession.to_string())),
        ) else {
            refusals = crate::Refusal::Refused;
            continue;
        };
        let label = problems
            .optional("title", Some(crate::mapped::source_text(&summary.title)))
            .map(Box::new);
        value.push(VariantHeader {
            identity: Variant {
                ids: vec![
                    VariantId::ClinVarVariation(identity),
                    VariantId::Vcv(summary.accession),
                ]
                .into(),
                representations: Box::default(),
                genes: Box::default(),
            },
            requested: None,
            label,
            transcripts: Box::default(),
            source: Source::ClinVar,
            record: SourceRecord {
                namespace: biodata::IdentifierNamespace::Unknown,
                id: record_id,
                url: None,
            },
            myvariant: None,
            sections: None,
            component_terms: Box::default(),
        });
    }
    Mapped {
        refusals,
        value,
        problems: problems.list,
    }
}
