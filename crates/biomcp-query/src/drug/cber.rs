//! Explain the Drugs@FDA coverage boundary for products identified by the Purple Book.
use crate::{Ctx, Outcome};
use biodata::{DrugId, Text};
use biomcp_adapters::purple_book::{self, CberProduct};
use biomcp_fetch::{Leg, RequestError};
use biomcp_types::{
    DrugApprovals, DrugGet, DrugLabel, DrugLabelHistory, DrugSearch, DrugSection, DrugSource,
    ReplyBody, Request, Source, SourceNotice, StepKind,
};

const SOURCE: Source = Source::PurpleBook;

pub(super) fn product(cx: &Ctx<'_>, name: &Text) -> Option<CberProduct> {
    let mut found = products(cx, name);
    found.pop().filter(|_| found.is_empty())
}

/// Every CBER licence with this name, as several have one proper name.
pub(super) fn products(cx: &Ctx<'_>, name: &Text) -> Vec<CberProduct> {
    read(cx, name, purple_book::cber_products)
}

/// The CBER licences whose product a typed name means: those with the name, else those whose
/// proper name has it as whole words.
pub(super) fn named(cx: &Ctx<'_>, name: &Text) -> Vec<CberProduct> {
    let found = read(cx, name, purple_book::products_with_name);
    if found.is_empty() {
        read(cx, name, purple_book::products_with_words)
    } else {
        found
    }
}

/// Only a shipped Purple Book that can't be read fails here; the reply then says nothing about
/// CBER.
fn read(
    cx: &Ctx<'_>,
    name: &Text,
    find: fn(&Leg<'_>, &str) -> Result<Vec<CberProduct>, RequestError>,
) -> Vec<CberProduct> {
    if cx.fetch.disabled(SOURCE) {
        return Vec::new();
    }
    let command = cx.fetch.command_deadline(cx.budget);
    let leg = cx.fetch.leg(&purple_book::SPEC, command.deadline());
    let found = find(&leg, name.as_str());
    let remaining = leg.command_remaining();
    drop(leg.finish());
    command.finish(remaining);
    found.unwrap_or_default()
}

pub(super) fn for_query(cx: &Ctx<'_>, query: &DrugGet) -> Option<CberProduct> {
    match (query.source(), query.sections()) {
        (DrugSource::Drugsfda, [DrugSection::Approvals]) => product(cx, query.input()),
        (DrugSource::OpenfdaLabel, [DrugSection::Label])
        | (DrugSource::Drugsfda, [DrugSection::LabelHistory]) => {
            let mut found = read(cx, query.input(), purple_book::products_with_name);
            found.pop().filter(|_| found.is_empty())
        }
        _ => None,
    }
}

/// The licence as the application number DailyMed and openFDA search by.
pub(super) fn application(
    product: &CberProduct,
    problems: &mut Vec<biomcp_types::Problem>,
) -> Option<DrugId> {
    crate::next::checked(format!("BLA{}", product.number()).parse(), SOURCE, problems)
}

/// Explain a confirmed zero on the first Drugs@FDA page for a named product.
pub(super) fn search_miss(
    cx: &Ctx<'_>,
    query: &DrugSearch,
    name: &Text,
    out: &mut Outcome,
) -> bool {
    // A sponsor filter or date window can also produce a zero.
    if query.source() != DrugSource::Drugsfda
        || query.applicant().is_some()
        || query.approved_from().is_some()
        || query.approved_to().is_some()
    {
        return false;
    }
    let Some(product) = product(cx, name) else {
        return false;
    };
    missing(cx, &product, false, out);
    true
}

pub(super) fn unresolved(
    cx: &Ctx<'_>,
    query: &DrugGet,
    product: &CberProduct,
    mut discovery: Outcome,
) -> Outcome {
    let label = query.source() == DrugSource::OpenfdaLabel;
    discovery.body = if label {
        DrugLabel::into_reply(query.clone(), None)
    } else if query.sections() == [DrugSection::LabelHistory] {
        DrugLabelHistory::into_reply(query.clone(), None)
    } else {
        DrugApprovals::into_reply(query.clone(), None)
    };
    missing(cx, product, label, &mut discovery);
    discovery
}

/// Report a CBER product whose label openFDA lacks after DailyMed also failed or listed no
/// matching set; never marks the reply `partial` when nothing was read (1600).
pub(super) fn no_label(
    cx: &Ctx<'_>,
    query: &DrugGet,
    product: &CberProduct,
    mut discovery: Outcome,
    dailymed_failure: Option<(
        biomcp_types::SourceOutcome,
        Option<biomcp_fetch::RequestError>,
    )>,
) -> Outcome {
    discovery.body = DrugLabel::into_reply(query.clone(), None);
    let url = format!(
        "https://dailymed.nlm.nih.gov/dailymed/search.cfm?labeltype=all&query=BLA{}",
        product.number()
    );
    let failed = dailymed_failure.is_some();
    if let Some((dm_source, local)) = dailymed_failure {
        discovery.local = discovery.local.or(local);
        if let Some(openfda) = discovery
            .sources
            .iter_mut()
            .find(|s| s.source == Source::OpenfdaLabel)
        {
            openfda.guide(format!(
                "openFDA does not carry this label, and DailyMed could not be read. Search DailyMed: {url}"
            ));
        }
        discovery.sources.push(dm_source);
    } else if let Some(openfda) = discovery
        .sources
        .iter_mut()
        .find(|s| s.source == Source::OpenfdaLabel)
    {
        openfda.guide(format!(
            "openFDA does not carry this label, and DailyMed lists no label set under licence BLA{} or the product's names. Search DailyMed: {url}",
            product.number()
        ));
    }
    disclose(cx, product, false, &mut discovery);
    crate::status::item(&mut discovery, false, failed, false);
    discovery
}

fn missing(cx: &Ctx<'_>, product: &CberProduct, label: bool, out: &mut Outcome) {
    disclose(cx, product, label, out);
    crate::status::item(out, true, false, true);
}

pub(super) fn disclose(
    cx: &Ctx<'_>,
    product: &CberProduct,
    label_missing: bool,
    out: &mut Outcome,
) {
    let mut source = product.cited();
    let mut message = format!(
        "Drugs@FDA excludes CBER-regulated products. Purple Book record: {}",
        product.url()
    );
    if label_missing {
        use std::fmt::Write;
        let _ = write!(
            message,
            ". For the label, search DailyMed: https://dailymed.nlm.nih.gov/dailymed/search.cfm?labeltype=all&query=BLA{}",
            product.number()
        );
    }
    source.notices.push(SourceNotice::RequestGuidance {
        data_date: None,
        message: message.into(),
        retry_after_seconds: None,
    });
    out.sources.push(source);
    if let Some(search) = crate::next::checked(
        Text::new(&format!("BLA{}", product.number()))
            .map_err(|_| biomcp_types::QueryInvalid::new(&["query"]))
            .and_then(|name| DrugSearch::named(name, DrugSource::PurpleBook, 1)),
        SOURCE,
        &mut out.problems,
    ) {
        out.next.push(crate::next::Step::run(
            StepKind::Disambiguate,
            &[SOURCE],
            Request::SearchDrug(search),
            cx.fresh,
        ));
    }
}
