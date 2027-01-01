//! Recover the current set from DailyMed after an openFDA miss, reading DailyMed SPL XML when
//! openFDA lacks the set and listing matching sets when several share a brand or license.
use super::{SOURCE, currency};
use crate::drug::{
    cber,
    label_sets::{self, Asker, Listings, Sets, Unread, one_or_many},
    resolve::within,
    selected_as,
};
use crate::{Ctx, Outcome, status};
use biodata::{DrugId, DrugIdentityLevel, Text};
use biomcp_adapters::dailymed::{self, CurrentLabel, Filter};
use biomcp_adapters::purple_book::CberProduct;
use biomcp_fetch::{Deadline, RequestError};
use biomcp_types::{
    DrugGet, DrugHeader, DrugNameMatch, DrugPage, DrugSearch, DrugSource, QueryInvalid, Reason,
    ReplyBody, Request, Source, SourceOutcome, SourceStatus, Status, StepKind,
};

/// Maximum number of other brand names listed in a shared-label notice.
const OTHER_BRANDS: usize = 10;

/// Outcome of consulting DailyMed after openFDA returned no label.
pub(in crate::drug) enum Recovery {
    /// Recovered a single label (from openFDA or DailyMed), listed several matching DailyMed sets,
    /// or failed while reading a confirmed DailyMed set.
    Answered(Vec<Outcome>),
    /// DailyMed answered cleanly with zero matching sets for this brand or application.
    Absent,
    /// DailyMed's listing could not be read (error, stale, or truncated).
    Failed {
        /// DailyMed source row describing why the listing could not be read.
        dailymed: SourceOutcome,
        /// Local transport/cache failure, when one occurred.
        local: Option<RequestError>,
    },
}

/// Recover the label of a brand that no CBER licence names, or of an application.
pub(in crate::drug) fn recover(
    cx: &Ctx<'_>,
    queries: &[DrugGet],
    filter: Filter<'_>,
    discovery: &mut Outcome,
) -> Recovery {
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    let listings = listings(cx, deadline);
    let listed = listings.list(filter).and_then(|rows| match filter {
        Filter::Name(asked) if rows.len() > 1 => listings
            .branded(asked, rows)
            .map(|(rows, titled)| if titled { rows } else { Vec::new() }),
        _ => Ok(rows),
    });
    let read = match listed.map(one_or_many) {
        Err(unread) => unread.into(),
        Ok(Sets::One(current)) => open(
            cx,
            queries,
            (filter, None, false),
            &current,
            deadline,
            discovery,
        ),
        Ok(Sets::Many(rows)) => {
            let says = uncarried(&label_sets::choice(rows.len()));
            let application = match filter {
                Filter::Application(id) => Some(id),
                _ => None,
            };
            Recovery::Answered(vec![multiple_sets(
                cx,
                queries,
                application,
                &rows,
                &says,
                discovery,
            )])
        }
        Ok(_) => Recovery::Absent,
    };
    command.finish(deadline.remaining());
    read
}

/// Recover the label of a CBER product by its licence and names, as `label-history` does.
pub(in crate::drug) fn recover_licence(
    cx: &Ctx<'_>,
    queries: &[DrugGet],
    product: &CberProduct,
    discovery: &mut Outcome,
) -> Recovery {
    let (Some(bla), Some(asked)) = (
        cber::application(product, &mut discovery.problems),
        queries.first().map(DrugGet::input),
    ) else {
        return Recovery::Absent;
    };
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    let (application, rows, says, partial) =
        match listings(cx, deadline).of_product(asked, product, &bla) {
            Err(unread) => return unread.into(),
            Ok(Sets::None) => return Recovery::Absent,
            Ok(Sets::One(current)) => {
                let asked = (Filter::Application(&bla), product.asked_brand(), true);
                let read = open(cx, queries, asked, &current, deadline, discovery);
                command.finish(deadline.remaining());
                return read;
            }
            Ok(Sets::Many(rows)) => {
                let says = label_sets::choice(rows.len());
                (Some(&bla), rows, says, false)
            }
            Ok(Sets::Generic(rows)) => {
                let says = label_sets::choice(rows.len());
                (None, rows, says, false)
            }
            Ok(Sets::OtherNames(rows)) => {
                let says = label_sets::other_names(product, rows.len());
                (Some(&bla), rows, says, true)
            }
            Ok(Sets::OtherLicences(rows)) => {
                let says = label_sets::other_licences(product, rows.len());
                (None, rows, says, true)
            }
        };
    command.finish(deadline.remaining());
    let says = uncarried(&says);
    let mut out = multiple_sets(cx, queries, application, &rows, &says, discovery);
    if partial {
        cber::disclose(cx, product, false, &mut out);
        status::item(&mut out, true, false, true);
    }
    Recovery::Answered(vec![out])
}

fn uncarried(says: &str) -> String {
    format!("openFDA does not carry this label. {says}")
}

/// Offer the sets of a proper name that DailyMed lists under several licences, where openFDA led
/// to the label of one of them. Without an answer from DailyMed that label stands.
pub(in crate::drug) fn shared_name(
    cx: &Ctx<'_>,
    queries: &[DrugGet],
    asked: &Text,
    opened: &mut [Outcome],
) -> Option<Vec<Outcome>> {
    let products = cber::products(cx, asked);
    if products
        .iter()
        .any(|product| product.asked_brand().is_some())
        || !opened
            .iter_mut()
            .any(|out| currency::identity(&mut out.body).is_some())
    {
        return None;
    }
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    let listings = listings(cx, deadline);
    let sets = match products.as_slice() {
        [] => return None,
        [only] => listings.of_product(asked, only, &cber::application(only, &mut Vec::new())?),
        several => listings.of_name(asked, several),
    };
    command.finish(deadline.remaining());
    let rows = match sets {
        Ok(Sets::Generic(rows)) => rows,
        Ok(Sets::Many(rows)) if products.len() > 1 && rows.len() > 1 => rows,
        _ => return None,
    };
    let discovery = status::empty(biomcp_types::ReplyData::Usage(
        biomcp_types::UsageError::argument("input".into()),
    ));
    let says = label_sets::choice(rows.len());
    Some(vec![multiple_sets(
        cx, queries, None, &rows, &says, &discovery,
    )])
}

/// The product's own current sets, when DailyMed lists some under its licence and name.
pub(in crate::drug) fn current_of(
    cx: &Ctx<'_>,
    queries: &[DrugGet],
    product: &CberProduct,
) -> Option<Vec<Outcome>> {
    let mut discovery = status::empty(biomcp_types::ReplyData::Usage(
        biomcp_types::UsageError::argument("input".into()),
    ));
    match recover_licence(cx, queries, product, &mut discovery) {
        Recovery::Answered(found)
            if found.iter().all(|out| {
                !matches!(out.status(), Status::Failed | Status::Absent)
                    && (out.status() == Status::Complete
                        || !matches!(out.body, biomcp_types::ReplyData::DrugPage { .. }))
            }) =>
        {
            Some(found)
        }
        _ => None,
    }
}

/// Recover what DailyMed lists under a name that no one licence or openFDA label owns, as
/// `label-history` does.
pub(in crate::drug) fn recover_name(
    cx: &Ctx<'_>,
    queries: &[DrugGet],
    asked: &Text,
    products: &[CberProduct],
) -> Recovery {
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    let mut discovery = status::empty(biomcp_types::ReplyData::Usage(
        biomcp_types::UsageError::argument("input".into()),
    ));
    let read = match listings(cx, deadline).of_name(asked, products) {
        Err(unread) => unread.into(),
        Ok(Sets::None) => Recovery::Absent,
        Ok(Sets::One(current)) => {
            let set = (Filter::Set(current.setid()), Some(asked.as_str()), true);
            open(cx, queries, set, &current, deadline, &mut discovery)
        }
        Ok(
            Sets::Many(rows)
            | Sets::Generic(rows)
            | Sets::OtherNames(rows)
            | Sets::OtherLicences(rows),
        ) => {
            let says = uncarried(&label_sets::choice(rows.len()));
            Recovery::Answered(vec![multiple_sets(
                cx, queries, None, &rows, &says, &discovery,
            )])
        }
    };
    command.finish(deadline.remaining());
    read
}

/// Offer what DailyMed lists under a name that openFDA and every source asked lack. Without an
/// answer from DailyMed the reply can't be `absent`.
pub(in crate::drug) fn after_miss(
    cx: &Ctx<'_>,
    queries: &[DrugGet],
    asked: &Text,
    mut absent: Vec<Outcome>,
) -> Vec<Outcome> {
    match recover_name(cx, queries, asked, &[]) {
        Recovery::Answered(found) => found,
        Recovery::Absent => absent,
        Recovery::Failed { dailymed, .. }
            if matches!(dailymed.reason, Some(Reason::Disabled | Reason::ReplayMiss)) =>
        {
            absent
        }
        Recovery::Failed { dailymed, local } => {
            for out in &mut absent {
                out.local = out.local.or(local);
                out.sources.push(dailymed.clone());
                status::item(out, false, true, false);
            }
            absent
        }
    }
}

fn listings<'a>(cx: &'a Ctx<'a>, deadline: Deadline<'a>) -> Listings<'a> {
    Listings {
        cx,
        deadline,
        asker: Asker::Label,
    }
}

impl From<Unread> for Recovery {
    fn from(unread: Unread) -> Self {
        Self::Failed {
            dailymed: *unread.source,
            local: unread.local,
        }
    }
}

/// Read one set. `listed` says that DailyMed lists the asked product in it; else its product names
/// are checked here.
fn open(
    cx: &Ctx<'_>,
    queries: &[DrugGet],
    (filter, brand, listed): (Filter<'_>, Option<&str>, bool),
    current: &CurrentLabel,
    deadline: Deadline<'_>,
    discovery: &mut Outcome,
) -> Recovery {
    let leg = cx.fetch.leg(&dailymed::SPEC, deadline).fresh(cx.fresh);
    let (products, product_notice) = match dailymed::product_names(&leg, current.setid()) {
        Ok(names) if !leg.take_report().stale => (Some(names), None),
        Ok(_) | Err(_) => (
            None,
            Some("DailyMed product names could not be read for this set."),
        ),
    };
    drop(leg.finish());

    // Choose only a set DailyMed lists under the requested brand.
    if let Filter::Name(asked) = filter {
        let confirmed = match products.as_deref() {
            Some(names) => names
                .iter()
                .any(|name| DrugNameMatch::same_identity(name.as_str(), asked.as_str())),
            None => dailymed::title_lists_brand(current.title().as_str(), asked.as_str()),
        };
        if !confirmed {
            return Recovery::Absent;
        }
    }

    let read = read_single(
        &within(cx, deadline.remaining()),
        queries,
        filter,
        brand,
        current,
        (products.as_deref(), product_notice),
        discovery,
    );
    match read {
        // DailyMed lists the product in this set, so a label that can't be read isn't a missing one.
        Recovery::Absent if listed => Unread::unlisted().into(),
        read => read,
    }
}

fn read_single(
    cx: &Ctx<'_>,
    queries: &[DrugGet],
    filter: Filter<'_>,
    brand: Option<&str>,
    current: &CurrentLabel,
    (products, product_notice): (Option<&[Text]>, Option<&str>),
    discovery: &mut Outcome,
) -> Recovery {
    let mut parts = match selected_as(cx, queries, current.setid(), false) {
        Ok(parts) => parts,
        Err(error) => {
            currency::guide(
                discovery,
                format!("Could not read DailyMed's current set ({error})."),
            );
            return Recovery::Absent;
        }
    };
    if parts.iter().any(|part| part.status() == Status::Failed) {
        return Recovery::Answered(parts);
    }
    let asked = match filter {
        Filter::Name(name) => Some(name.as_str()),
        _ => brand,
    };
    for part in &mut parts {
        let Some(header) = currency::identity(&mut part.body) else {
            currency::guide(
                discovery,
                format!(
                    "openFDA does not carry this label, and DailyMed did not supply set {}. View on DailyMed: https://dailymed.nlm.nih.gov/dailymed/drugInfo.cfm?setid={}",
                    current.setid(),
                    current.setid()
                ),
            );
            return Recovery::Absent;
        };
        let from_dailymed = part
            .sources
            .iter()
            .any(|source| source.source == Source::Dailymed);
        // Fill in the application DailyMed listed this set under only when the label names none.
        // A label that names another application must fail the final identity check.
        if let Filter::Application(id) = filter
            && header.application_numbers.is_empty()
            && let Some(application) =
                crate::next::checked(Text::new(&id.to_string()), SOURCE, &mut part.problems)
        {
            header.application_numbers = [application].into();
        }
        let notice = apply_products(
            header,
            asked,
            products,
            Some(current.title()),
            &mut part.problems,
        );
        if !from_dailymed {
            currency::guide(part, "DailyMed identifies this as the current label set.");
        }
        if let Some(notice) = notice {
            currency::guide(part, notice);
        }
        if let Some(notice) = product_notice {
            currency::guide(part, notice);
        }
        if !from_dailymed {
            currency::disclose(part, currency::Listing::Active(current.spl_version()));
        }
    }
    Recovery::Answered(parts)
}

/// List all matching DailyMed sets without picking one by guess, offering each as the same
/// label read the caller asked for.
fn multiple_sets(
    cx: &Ctx<'_>,
    queries: &[DrugGet],
    application: Option<&DrugId>,
    rows: &[CurrentLabel],
    says: &str,
    discovery: &Outcome,
) -> Outcome {
    let Some(first) = queries.first() else {
        return status::empty(biomcp_types::ReplyData::Usage(
            biomcp_types::UsageError::argument("input".into()),
        ));
    };
    let search = match DrugSearch::named(first.input().clone(), DrugSource::OpenfdaLabel, 50) {
        Ok(search) => search,
        Err(_) => {
            return status::empty(biomcp_types::ReplyData::Usage(
                biomcp_types::UsageError::argument("input".into()),
            ));
        }
    };
    let mut out = status::empty(DrugPage::into_reply(search.clone(), None));
    out.problems.extend(discovery.problems.iter().cloned());
    let mut openfda = discovery
        .sources
        .iter()
        .find(|source| source.source == SOURCE)
        .cloned()
        .unwrap_or_else(|| biomcp_adapters::registry::outcome(SOURCE, SourceStatus::Ok));
    openfda.guide(says.to_owned());
    out.sources.push(openfda);
    let mut dm = biomcp_adapters::registry::outcome(Source::Dailymed, SourceStatus::Ok);
    dm.count = Some(rows.len() as u64);
    dm.retrieved_count = Some(rows.len() as u32);
    out.sources.push(dm);

    let headings: Vec<&str> = queries
        .iter()
        .filter_map(|query| query.label_section())
        .map(Text::as_str)
        .collect();
    let app_number = application.and_then(|id| {
        crate::next::checked(
            Text::new(&id.to_string()),
            Source::Dailymed,
            &mut out.problems,
        )
    });
    let mut items = Vec::with_capacity(rows.len());
    for row in rows {
        items.push(listing_header(row, app_number.as_ref(), &mut out.problems));
        if let Some(get) = crate::next::checked(
            asked_for_set(first, &headings, row.setid()),
            Source::OpenfdaLabel,
            &mut out.problems,
        ) {
            out.next.push(crate::next::Step::run(
                StepKind::Disambiguate,
                &[Source::OpenfdaLabel],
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

fn listing_header(
    row: &CurrentLabel,
    app_number: Option<&Text>,
    problems: &mut Vec<biomcp_types::Problem>,
) -> DrugHeader {
    let mut header = DrugHeader::new(
        DrugSource::OpenfdaLabel,
        row.setid().clone(),
        DrugIdentityLevel::SplSet,
    );
    header.name = Some(row.title().clone());
    header.version = crate::next::checked(
        Text::new(&row.spl_version().to_string()),
        Source::Dailymed,
        problems,
    );
    header.effective_date = row.published_date().map(Into::into);
    if let Some(app) = app_number {
        header.application_numbers = vec![app.clone()].into();
    }
    header.url = crate::next::checked(
        Text::new(&format!(
            "https://dailymed.nlm.nih.gov/dailymed/drugInfo.cfm?setid={}",
            row.setid()
        )),
        Source::Dailymed,
        problems,
    );
    header
}

fn asked_for_set(
    query: &DrugGet,
    headings: &[&str],
    set: &biodata::DrugId,
) -> Result<DrugGet, QueryInvalid> {
    let read = query.with_native_id(set.clone())?;
    match headings {
        [_, _, ..] => read.for_label(
            Text::new(&headings.join(",")).map_err(|_| QueryInvalid::new(&["label_section"]))?,
        ),
        _ => Ok(read),
    }
}

/// Name the label from DailyMed's published product names for the set, preferring the brand asked
/// for when the set publishes it, and return a notice naming any other brands the set covers.
pub(super) fn apply_products(
    header: &mut DrugHeader,
    asked: Option<&str>,
    products: Option<&[Text]>,
    title: Option<&Text>,
    problems: &mut Vec<biomcp_types::Problem>,
) -> Option<String> {
    if let Some(products) = products.filter(|list| !list.is_empty()) {
        if let Some(matched) = asked.and_then(|asked| {
            products
                .iter()
                .find(|name| DrugNameMatch::same_identity(name.as_str(), asked))
        }) {
            header.name = Some(matched.clone());
        } else if header.name.is_none() {
            header.name = products.first().cloned();
        }
        let others: Vec<&str> = products
            .iter()
            .filter(|name| {
                header.name.as_ref().is_none_or(|shown| {
                    !DrugNameMatch::same_identity(name.as_str(), shown.as_str())
                })
            })
            .map(Text::as_str)
            .collect();
        return shared_notice(&others);
    }
    if header.name.is_none()
        && let Some((name, _)) = title.and_then(|title| title.as_str().split_once(" ("))
    {
        header.name = crate::next::checked(Text::new(name), SOURCE, problems);
    }
    None
}

fn shared_notice(others: &[&str]) -> Option<String> {
    if others.is_empty() {
        return None;
    }
    let listed = others
        .iter()
        .take(OTHER_BRANDS)
        .copied()
        .collect::<Vec<_>>()
        .join(", ");
    let names = match others.len().saturating_sub(OTHER_BRANDS) {
        0 => listed,
        more => format!("{listed}, and {more} more"),
    };
    Some(format!(
        "This label also covers {names}, which DailyMed lists under this set."
    ))
}
