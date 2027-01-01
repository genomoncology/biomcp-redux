//! Find DailyMed SPL label sets for a product absent from Drugs@FDA.
use super::super::cber;
use crate::{Ctx, Outcome, status};
use biodata::{DrugId, DrugIdentityLevel, Text};
use biomcp_adapters::{
    dailymed::{self, CurrentLabel, Filter},
    purple_book::CberProduct,
};
use biomcp_fetch::{Deadline, Leg, RequestError};
use biomcp_types::{
    DrugGet, DrugHeader, DrugLabelHistory, DrugNameMatch, DrugPage, DrugSearch, DrugSource, Reason,
    ReplyBody, Request, Source, SourceOutcome, SourceStatus, StepKind,
};

pub(super) enum FoundSets {
    One(CurrentLabel),
    Many(Vec<CurrentLabel>),
    None,
    Failed {
        source: SourceOutcome,
        local: Option<RequestError>,
    },
}

/// The product's label sets, and whether none of their titles names the brand asked for.
pub(super) fn discover_cber(
    cx: &Ctx<'_>,
    query: &DrugGet,
    product: &CberProduct,
    bla: Option<&DrugId>,
    deadline: Deadline<'_>,
) -> (FoundSets, bool) {
    if product.several_brands()
        && let Some(bla) = bla
    {
        let rows = match discover_filter(cx, Filter::Application(bla), deadline) {
            FoundSets::One(row) => vec![row],
            FoundSets::Many(rows) => rows,
            other => return (other, false),
        };
        return match cber::titled(product, rows) {
            cber::Titled::Named(rows) => (classify(rows), false),
            cber::Titled::Unnamed(rows) => (FoundSets::Many(rows), true),
        };
    }
    if let Some(bla) = bla {
        match discover_filter(cx, Filter::Application(bla), deadline) {
            FoundSets::None => {}
            other => return (other, false),
        }
    }
    (discover_name(cx, query.input(), deadline), false)
}

pub(super) fn discover_filter(
    cx: &Ctx<'_>,
    filter: Filter<'_>,
    deadline: Deadline<'_>,
) -> FoundSets {
    let leg = cx
        .fetch
        .leg(&dailymed::LABEL_SPEC, deadline)
        .fresh(cx.fresh);
    match dailymed::current_label(&leg, filter) {
        Ok(Some(rows)) => {
            drop(leg.finish());
            classify(rows)
        }
        Ok(None) => failed_truncated(leg),
        Err(error) => failed_request(leg, error),
    }
}

pub(super) fn discover_name(cx: &Ctx<'_>, asked: &Text, deadline: Deadline<'_>) -> FoundSets {
    let leg = cx
        .fetch
        .leg(&dailymed::LABEL_SPEC, deadline)
        .fresh(cx.fresh);
    let rows = match dailymed::current_label(&leg, Filter::Name(asked)) {
        Ok(Some(rows)) => rows,
        Ok(None) => return failed_truncated(leg),
        Err(error) => return failed_request(leg, error),
    };
    let mut exact: Vec<CurrentLabel> = Vec::new();
    let mut prefix: Vec<CurrentLabel> = Vec::new();
    let single_row = rows.len() == 1;
    for row in rows {
        if single_row || dailymed::title_lists_brand(row.title().as_str(), asked.as_str()) {
            exact.push(row);
        } else if dailymed::title_starts_with_words(row.title().as_str(), asked.as_str()) {
            prefix.push(row);
        }
    }
    if exact.len() == 1
        && let Some(only) = exact.first()
    {
        let confirmed = match dailymed::product_names_label(&leg, only.setid()) {
            Ok(names) => names
                .iter()
                .any(|name| DrugNameMatch::same_identity(name.as_str(), asked.as_str())),
            Err(_) => dailymed::title_lists_brand(only.title().as_str(), asked.as_str()),
        };
        if !confirmed
            && let Some(only) = exact.pop()
            && dailymed::title_starts_with_words(only.title().as_str(), asked.as_str())
        {
            prefix.push(only);
        }
    }
    drop(leg.finish());
    if !exact.is_empty() {
        classify(exact)
    } else if !prefix.is_empty() {
        // Offer whole-word prefix matches as choices without opening even when only one matches.
        FoundSets::Many(prefix)
    } else {
        FoundSets::None
    }
}

fn failed_truncated(leg: Leg<'_>) -> FoundSets {
    drop(leg.finish());
    FoundSets::Failed {
        source: biomcp_adapters::registry::outcome(
            Source::Dailymed,
            SourceStatus::Failed(Some(Reason::Unavailable)),
        ),
        local: None,
    }
}

fn failed_request(leg: Leg<'_>, error: RequestError) -> FoundSets {
    let source = status::source(Source::Dailymed, leg.finish(), Some(error));
    FoundSets::Failed {
        source,
        local: status::local(error),
    }
}

fn classify(mut rows: Vec<CurrentLabel>) -> FoundSets {
    match rows.len() {
        0 => FoundSets::None,
        1 => rows.pop().map_or(FoundSets::None, FoundSets::One),
        _ => FoundSets::Many(rows),
    }
}

pub(super) fn multiple_sets(
    cx: &Ctx<'_>,
    query: &DrugGet,
    app_number: Option<&Text>,
    rows: &[CurrentLabel],
    unnamed: Option<&CberProduct>,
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
            let noun = if rows.len() == 1 {
                "label set"
            } else {
                "label sets"
            };
            copy.guide(match unnamed {
                Some(product) => format!(
                    "Drugs@FDA does not hold this product. {}",
                    cber::unnamed_sets(product, rows.len())
                ),
                None => format!(
                    "Drugs@FDA does not hold this product. DailyMed lists {} matching {noun}; choose one by set ID.",
                    rows.len()
                ),
            });
        }
        out.sources.push(copy);
    }
    let mut dm = biomcp_adapters::registry::outcome(Source::Dailymed, SourceStatus::Ok);
    dm.count = Some(rows.len() as u64);
    dm.retrieved_count = Some(rows.len() as u32);
    out.sources.push(dm);
    let mut items = Vec::with_capacity(rows.len());
    for row in rows {
        items.push(set_header(row, app_number, None, &mut out.problems));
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
    dm_source: SourceOutcome,
    local: Option<RequestError>,
) -> Outcome {
    discovery.body = DrugLabelHistory::into_reply(query.clone(), None);
    discovery.local = discovery.local.or(local);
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
    discovery.sources.push(dm_source);
    cber::disclose(cx, product, false, &mut discovery);
    status::item(&mut discovery, false, true, false);
    discovery
}
