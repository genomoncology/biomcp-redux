//! Offer or head DailyMed SPL label sets for a product absent from Drugs@FDA.
use super::super::{cber, label_sets::Unread};
use crate::{Ctx, Outcome, status};
use biodata::{DrugIdentityLevel, Text};
use biomcp_adapters::{dailymed::CurrentLabel, purple_book::CberProduct};
use biomcp_types::{
    DrugGet, DrugHeader, DrugLabelHistory, DrugPage, DrugSearch, DrugSource, ReplyBody, Request,
    Source, SourceStatus, StepKind,
};

/// Offer the sets to choose from; `guide` says what they are. Sets that can be another product's
/// go by their whole title.
pub(super) fn multiple_sets(
    cx: &Ctx<'_>,
    query: &DrugGet,
    app_number: Option<&Text>,
    rows: &[CurrentLabel],
    guide: &str,
    discovery: &Outcome,
) -> Outcome {
    let search = match DrugSearch::named(query.input().clone(), DrugSource::OpenfdaLabel, 50) {
        Ok(search) => search,
        Err(_) => {
            return status::empty(biomcp_types::ReplyData::Usage(
                biomcp_types::UsageError::argument("input".into()),
            ));
        }
    };
    let mut out = status::empty(DrugPage::into_reply(search.clone(), None));
    out.problems.extend(discovery.problems.iter().cloned());
    for source in &discovery.sources {
        let mut copy = source.clone();
        if copy.source == Source::Drugsfda {
            copy.guide(guide);
        }
        out.sources.push(copy);
    }
    let mut dm = biomcp_adapters::registry::outcome(Source::Dailymed, SourceStatus::Ok);
    dm.count = Some(rows.len() as u64);
    dm.retrieved_count = Some(rows.len() as u32);
    out.sources.push(dm);
    let mut items = Vec::with_capacity(rows.len());
    for row in rows {
        let title = Some(row.title().clone());
        items.push(set_header(row, app_number, title, &mut out.problems));
        offer_set(cx, query, row, &mut out);
    }
    let returned = items.len() as u32;
    let total = items.len() as u64;
    out.page = Some(status::page_info(0, returned, total));
    out.body = (DrugPage {
        items: items.into(),
        total: Some(total),
        application_type_matched: None,
        application_type_not_stated: None,
    })
    .with_query(search);
    status::item(&mut out, true, false, false);
    out
}

/// Offer a set's history as a next step.
pub(super) fn offer_set(cx: &Ctx<'_>, query: &DrugGet, row: &CurrentLabel, out: &mut Outcome) {
    if let Some(set_text) = crate::next::checked(
        Text::new(&row.setid().to_string()),
        Source::Dailymed,
        &mut out.problems,
    ) && let Some(get) = crate::next::checked(
        query.with_name(set_text),
        Source::Dailymed,
        &mut out.problems,
    ) {
        out.next.push(crate::next::Step::run(
            StepKind::Disambiguate,
            &[Source::Dailymed],
            Request::GetDrug(get),
            cx.fresh,
        ));
    }
}

pub(super) fn set_header(
    current: &CurrentLabel,
    app_number: Option<&Text>,
    preferred_name: Option<Text>,
    problems: &mut Vec<biomcp_types::Problem>,
) -> DrugHeader {
    let mut header = DrugHeader::new(
        DrugSource::OpenfdaLabel,
        current.setid().clone(),
        DrugIdentityLevel::SplSet,
    );
    header.name = preferred_name.or_else(|| {
        current
            .title()
            .as_str()
            .split_once(" (")
            .and_then(|(brand, _)| {
                crate::next::checked(Text::new(brand.trim()), Source::Dailymed, problems)
            })
            .or_else(|| Some(current.title().clone()))
    });
    header.version = crate::next::checked(
        Text::new(&current.spl_version().to_string()),
        Source::Dailymed,
        problems,
    );
    header.effective_date = current.published_date().map(Into::into);
    if let Some(app) = app_number {
        header.application_numbers = vec![app.clone()].into();
    }
    header.url = crate::next::checked(
        Text::new(&format!(
            "https://dailymed.nlm.nih.gov/dailymed/drugInfo.cfm?setid={}",
            current.setid()
        )),
        Source::Dailymed,
        problems,
    );
    header
}

pub(super) fn failed_cber(
    cx: &Ctx<'_>,
    query: &DrugGet,
    product: &CberProduct,
    mut discovery: Outcome,
    unread: Unread,
) -> Outcome {
    discovery.body = DrugLabelHistory::into_reply(query.clone(), None);
    discovery.local = discovery.local.or(unread.local);
    let url = format!(
        "https://dailymed.nlm.nih.gov/dailymed/search.cfm?labeltype=all&query=BLA{}",
        product.number()
    );
    if let Some(fda) = discovery
        .sources
        .iter_mut()
        .find(|row| row.source == Source::Drugsfda)
    {
        fda.guide(format!(
            "Drugs@FDA does not hold this product, and DailyMed could not be read. Search DailyMed: {url}"
        ));
    }
    discovery.sources.push(*unread.source);
    cber::disclose(cx, product, false, &mut discovery);
    status::item(&mut discovery, false, true, false);
    discovery
}
