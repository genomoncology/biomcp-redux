mod eligibility;
mod publications;
pub(in crate::trial) mod results;
mod sites;
use super::Snapshot;
use crate::{Outcome, TrialArmProjection};
use biodata::{NctId, Text};
use biomcp_fetch::{CacheError, RequestError};
use biomcp_types::{
    Request, Section, Source, SourceRecord, StepKind, TrialCardItem, TrialGet, TrialRecords,
    TrialSection, TrialSections,
};

/// A character offset must fall inside the text; a record offset past the end is an empty page.
/// The text length an offset is past, when it is past the end of the eligibility text.
pub(super) fn past_text(query: &TrialGet, snapshot: &Snapshot) -> Option<usize> {
    let d = &snapshot.detail;
    match query.sections().first() {
        Some(TrialSection::Eligibility) => {
            let total = d
                .eligibility
                .as_ref()
                .and_then(|e| e.criteria.as_ref())
                .map_or(0, |s| s.as_str().chars().count());
            (query.offset() as usize > total).then_some(total)
        }
        _ => None,
    }
}
pub(super) fn render(
    query: &TrialGet,
    input: NctId,
    snapshot: Snapshot,
    pool: Option<Text>,
    out: &mut Outcome,
    arm_projection: Option<&TrialArmProjection<'_>>,
    batch_bytes: usize,
) -> Result<TrialCardItem, RequestError> {
    let requested = |section| {
        query.sections().contains(&section) || query.sections().contains(&TrialSection::All)
    };
    let id = snapshot.detail.nct_id;
    let mut sections = TrialSections::default();
    if requested(TrialSection::Eligibility) {
        sections.eligibility = Some(eligibility::render(query, &snapshot, pool.as_ref(), out));
    }
    results::render(
        query,
        &snapshot,
        pool.as_ref(),
        &mut sections,
        out,
        batch_bytes,
    )?;
    records_sections(
        query,
        &snapshot,
        pool.as_ref(),
        &mut sections,
        out,
        arm_projection,
    )?;
    sites::render(query, &snapshot, pool.as_ref(), &mut sections, out)?;
    publications::render(query, &snapshot, pool.as_ref(), &mut sections, out)?;
    let status = crate::status::item_status(true, false, super::partial(&snapshot));
    // Offer the full identifier list before the unrequested section links.
    let card = prepare_card(query, id, snapshot.detail.card, out);
    for section in biomcp_types::TrialSource::Ctgov
        .sections()
        .iter()
        .copied()
        .filter(|s| !requested(*s))
    {
        out.next.push(crate::next::Step::run(
            StepKind::Section,
            &[query.source().source()],
            Request::GetTrial(TrialGet::single(id, Some(section), query.limit())),
            false,
        ));
    }
    out.problems
        .extend(snapshot.detail.problems.iter().cloned());
    for problem in &snapshot.processing_problems {
        if !out.problems.contains(problem) {
            out.problems.push(problem.clone());
        }
    }
    Ok(TrialCardItem {
        input,
        status,
        card: Some(card),
        fetched: snapshot.fetched,
        sections: (!query.sections().is_empty()).then_some(sections),
        more: biomcp_types::TrialSource::Ctgov
            .sections()
            .iter()
            .copied()
            .filter(|s| !requested(*s))
            .collect(),
        failure: None,
    })
}
/// Trim repeated card prose on multi-trial section reads or omit secondary IDs on single-trial reads.
fn prepare_card(
    query: &TrialGet,
    id: NctId,
    protocol: biodata::TrialProtocol,
    out: &mut Outcome,
) -> biomcp_types::TrialPostedCard {
    let mut card = biomcp_types::TrialPostedCard {
        protocol,
        more_ids: None,
        conditions_total: None,
        interventions_total: None,
        omitted: Vec::new(),
    };
    let section_only =
        !query.sections().is_empty() && !query.sections().contains(&TrialSection::All);
    if !section_only {
        return card;
    }
    if query.input().len() > 1 {
        card.conditions_total = cap_names(
            &mut card.protocol.conditions,
            "conditions",
            &mut card.omitted,
        );
        card.interventions_total = cap_names(
            &mut card.protocol.interventions,
            "interventions",
            &mut card.omitted,
        );
        if card.protocol.summary.official_title.take().is_some() {
            card.omitted.push("official_title".into());
        }
        if card.protocol.brief_summary.take().is_some() {
            card.omitted.push("brief_summary".into());
        }
        if card.protocol.secondary_ids.take().is_some() {
            card.omitted.push("secondary_ids".into());
        }
        return card;
    }
    let more_ids = card
        .protocol
        .secondary_ids
        .as_ref()
        .is_some_and(|ids| !ids.is_empty());
    if more_ids {
        card.protocol.secondary_ids = None;
        card.more_ids = Some(true);
        out.next.push(crate::next::Step::run(
            StepKind::Section,
            &[query.source().source()],
            Request::GetTrial(TrialGet::single(id, None, query.limit())),
            false,
        ));
    }
    card
}

fn cap_names(names: &mut Box<[Box<str>]>, field: &str, omitted: &mut Vec<Box<str>>) -> Option<u64> {
    let total = names.len();
    if total <= biomcp_types::TrialHeader::NAME_LIMIT {
        return None;
    }
    let mut first = std::mem::take(names).into_vec();
    first.truncate(biomcp_types::TrialHeader::NAME_LIMIT);
    *names = first.into();
    omitted.push(field.into());
    Some(total as u64)
}

pub(in crate::trial) fn records<T: Clone>(
    query: &TrialGet,
    rows: &[T],
    budget: usize,
    size: impl Fn(&T) -> Result<Vec<u8>, serde_json::Error>,
) -> Result<TrialRecords<T>, RequestError> {
    let mut items = Vec::new();
    let mut bytes = 0;
    for item in rows
        .iter()
        .skip(query.offset() as usize)
        .take(query.limit() as usize)
    {
        let size = size(item).map_err(|_| CacheError::Encoding)?.len() + 1;
        if !items.is_empty() && bytes + size > budget {
            break;
        }
        bytes += size;
        items.push(item.clone());
    }
    Ok(TrialRecords::new(
        query.offset(),
        rows.len() as u32,
        items.into(),
    ))
}
pub(super) fn section<T>(page: TrialRecords<T>, id: NctId) -> Section<TrialRecords<T>> {
    if page.total == 0 {
        Section::Empty {
            source: Source::ClinicalTrialsGov,
            record: record(id),
        }
    } else {
        Section::Data {
            source: Source::ClinicalTrialsGov,
            data: page,
        }
    }
}
fn record(id: NctId) -> Option<SourceRecord> {
    Text::new(&id.to_string())
        .ok()
        .map(|id| SourceRecord::unstated(id, None))
}
pub(in crate::trial) fn advance(
    query: &TrialGet,
    id: NctId,
    section: TrialSection,
    pool: Option<&Text>,
    end: u32,
    total: u32,
    out: &mut Outcome,
) {
    if end < total
        && let Some(pool) = pool
    {
        out.next.push(crate::next::Step::run(
            StepKind::Page,
            &[query.source().source()],
            Request::GetTrial(query.page(id, section, pool.clone(), end)),
            false,
        ));
    }
}

fn records_sections(
    query: &TrialGet,
    snapshot: &Snapshot,
    pool: Option<&Text>,
    sections: &mut TrialSections,
    out: &mut Outcome,
    arm_projection: Option<&TrialArmProjection<'_>>,
) -> Result<(), RequestError> {
    let id = snapshot.detail.nct_id;
    let requested = |section| {
        query.sections().contains(&section) || query.sections().contains(&TrialSection::All)
    };
    if requested(TrialSection::Outcomes) {
        let items = &snapshot.detail.outcomes;
        let mut page = records(query, items, 8000, serde_json::to_vec)?;
        continue_records(&mut page, query, id, TrialSection::Outcomes, pool);
        advance(
            query,
            id,
            TrialSection::Outcomes,
            pool,
            page.offset + page.items.len() as u32,
            page.total,
            out,
        );
        sections.outcomes = Some(section(page, id));
    }
    if requested(TrialSection::Arms) {
        sections.arms = Some(super::arms::render(
            query,
            snapshot,
            pool,
            out,
            arm_projection,
        )?);
    }
    Ok(())
}

pub(in crate::trial) fn continuation(
    query: &TrialGet,
    id: NctId,
    section: TrialSection,
    pool: Option<&Text>,
    end: u32,
    total: u32,
) -> Option<TrialGet> {
    pool.filter(|_| end < total)
        .map(|p| query.page(id, section, p.clone(), end))
}
pub(in crate::trial) fn continue_records<T>(
    page: &mut TrialRecords<T>,
    query: &TrialGet,
    id: NctId,
    section: TrialSection,
    pool: Option<&Text>,
) {
    page.continuation = continuation(
        query,
        id,
        section,
        pool,
        page.offset + page.items.len() as u32,
        page.total,
    );
}
