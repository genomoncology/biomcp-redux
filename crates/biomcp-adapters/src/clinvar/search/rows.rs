//! Map checked native identities while preserving the source page window.
use super::{Page, SearchPage, Summaries};
use crate::{Mapped, mapped::Problems};
use biodata::{Variant, VariantId};
use biomcp_types::{Source, SourceRecord, VariantHeader};

use super::super::synonymous::Matches;

pub(super) fn mapped_page(
    page: Page,
    summaries: Option<Summaries>,
    matched: Option<&Matches>,
) -> SearchPage {
    let consumed = page.idlist.len() as u32;
    let mut problems = Problems {
        source: Source::ClinVar,
        record: None,
        list: Vec::new(),
    };
    let mut refusals = crate::Refusal::None;
    let rows = page
        .idlist
        .into_iter()
        .filter_map(|id| {
            let Some(id) = problems.required("idlist", id.value()) else {
                refusals = crate::Refusal::Refused;
                return None;
            };
            if matched.is_some_and(|ids| !ids.contains(&id.identity.get().to_string())) {
                return None;
            }
            let mut ids = vec![VariantId::ClinVarVariation(id.identity)];
            let mut record_id = id.text;
            let mut label = None;
            if let Some(summaries) = &summaries {
                let Some(summary) =
                    problems.required("uid", summaries.get(&id.identity.get().to_string()))
                else {
                    refusals = crate::Refusal::Refused;
                    return None;
                };
                ids.push(VariantId::Vcv(summary.accession));
                let Some(accession) = problems.optional(
                    "accession",
                    Some(biodata::Text::new(&summary.accession.to_string())),
                ) else {
                    refusals = crate::Refusal::Refused;
                    return None;
                };
                record_id = accession;
                label = problems
                    .optional("title", Some(crate::mapped::source_text(&summary.title)))
                    .map(Box::new);
            }
            let record = SourceRecord {
                namespace: biodata::IdentifierNamespace::Unknown,
                id: record_id,
                url: None,
            };
            Some(VariantHeader {
                identity: Variant {
                    ids: ids.into(),
                    representations: Box::default(),
                    genes: Box::default(),
                },
                requested: None,
                label,
                transcripts: Box::default(),
                source: Source::ClinVar,
                record,
                myvariant: None,
                sections: None,
                component_terms: Box::default(),
            })
        })
        .collect();
    SearchPage {
        total: page.count,
        consumed,
        rows: Mapped {
            refusals,
            value: rows,
            problems: problems.list,
        },
    }
}
