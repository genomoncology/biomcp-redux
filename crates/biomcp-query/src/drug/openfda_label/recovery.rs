//! Recover the current set from DailyMed after an openFDA miss, reading DailyMed SPL XML when
//! openFDA lacks the set and listing matching sets when several share a brand or license.
use super::{SOURCE, currency};
use crate::drug::{
    cber,
    label_sets::{self, Unread},
    resolve::within,
    selected_as,
};
use crate::{Ctx, Outcome, status};
use biodata::{DrugId, Text};
use biomcp_adapters::dailymed::{self, CurrentLabel, Filter};
use biomcp_fetch::RequestError;
use biomcp_types::{
    DrugGet, DrugHeader, DrugNameMatch, QueryInvalid, Source, SourceOutcome, Status,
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

/// Recover the label of an application from the sets that DailyMed lists under it.
pub(in crate::drug) fn recover(
    cx: &Ctx<'_>,
    queries: &[DrugGet],
    application: &DrugId,
    discovery: &mut Outcome,
) -> Recovery {
    let command = cx.fetch.command_deadline(cx.budget);
    let leg = cx.fetch.leg(&dailymed::SPEC, command.deadline()).fresh(cx.fresh);
    let listed = match currency::current(&leg, Filter::Application(application)) {
        Ok(rows) => {
            let remaining = leg.command_remaining();
            drop(leg.finish());
            command.finish(remaining);
            rows.ok_or_else(Unread::unlisted)
        }
        Err(error) => Err(Unread::request(leg, error)),
    };
    match listed.as_deref() {
        Ok([]) => Recovery::Absent,
        Ok([only]) => read_single(cx, queries, (None, Some(application)), only, discovery),
        Ok(rows) => {
            let says = (label_sets::choice(rows.len()), false);
            offer(cx, queries, (rows, Some(application)), says, discovery)
        }
        Err(_) => listed.map_or_else(Recovery::from, |_| Recovery::Absent),
    }
}

/// Recover the label of a typed name from what DailyMed and the name's licences have.
pub(in crate::drug) fn recover_name(
    cx: &Ctx<'_>,
    queries: &[DrugGet],
    asked: &Text,
    discovery: &mut Outcome,
) -> Recovery {
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    let found = label_sets::of(cx, deadline, &dailymed::SPEC, asked);
    let remaining = deadline.remaining();
    command.finish(remaining);
    let found = match found {
        Ok(Some(found)) => found,
        Ok(None) => return Recovery::Absent,
        Err(unread) => return unread.into(),
    };
    let application = found.application.as_ref();
    let Some(current) = &found.open else {
        let says = (found.says.clone(), found.partial);
        let mut offered = offer(cx, queries, (&found.rows, application), says, discovery);
        if let (Recovery::Answered(parts), [only]) = (&mut offered, found.licences.as_slice()) {
            for part in parts {
                cber::disclose(cx, only, false, part);
            }
        }
        return offered;
    };
    let cx = &within(cx, remaining);
    match read_single(cx, queries, (Some(asked.as_str()), application), current, discovery) {
        Recovery::Answered(mut parts) => {
            for (part, query) in parts.iter_mut().zip(queries) {
                if !found.says.is_empty() {
                    currency::guide(part, found.says.as_str());
                }
                label_sets::offer_others(cx, query, &found, part);
                if found.partial && part.status() == Status::Complete {
                    status::item(part, true, false, true);
                }
            }
            Recovery::Answered(parts)
        }
        // DailyMed has this set, so a label that can't be read isn't a missing one.
        Recovery::Absent => Unread::unlisted().into(),
        failed => failed,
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

/// Offer the sets to choose from, each as the same label read the caller asked for.
fn offer(
    cx: &Ctx<'_>,
    queries: &[DrugGet],
    sets: (&[CurrentLabel], Option<&DrugId>),
    (says, partial): (String, bool),
    discovery: &Outcome,
) -> Recovery {
    let Some(first) = queries.first() else {
        return Recovery::Absent;
    };
    let headings: Vec<&str> = queries
        .iter()
        .filter_map(|query| query.label_section())
        .map(Text::as_str)
        .collect();
    let says = format!("openFDA does not carry this label. {says}");
    let read = |set: &DrugId| asked_for_set(first, &headings, set);
    Recovery::Answered(vec![label_sets::offer(
        cx,
        first,
        sets,
        (&says, partial),
        discovery,
        read,
    )])
}

fn read_single(
    cx: &Ctx<'_>,
    queries: &[DrugGet],
    (asked, application): (Option<&str>, Option<&DrugId>),
    current: &CurrentLabel,
    discovery: &mut Outcome,
) -> Recovery {
    let command = cx.fetch.command_deadline(cx.budget);
    let leg = cx.fetch.leg(&dailymed::SPEC, command.deadline()).fresh(cx.fresh);
    let (products, product_notice) = match dailymed::product_names(&leg, current.setid()) {
        Ok(names) if !leg.take_report().stale => (Some(names), None),
        Ok(_) | Err(_) => (
            None,
            Some("DailyMed product names could not be read for this set."),
        ),
    };
    let remaining = leg.command_remaining();
    drop(leg.finish());
    command.finish(remaining);
    let cx = &within(cx, remaining);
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
        if let Some(id) = application
            && header.application_numbers.is_empty()
            && let Some(application) =
                crate::next::checked(Text::new(&id.to_string()), SOURCE, &mut part.problems)
        {
            header.application_numbers = [application].into();
        }
        let notice = apply_products(
            header,
            asked,
            products.as_deref(),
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

fn asked_for_set(
    query: &DrugGet,
    headings: &[&str],
    set: &DrugId,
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
