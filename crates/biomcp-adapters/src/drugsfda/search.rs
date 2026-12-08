//! Drugs@FDA application search by name group, applicant prefix and requested order.
use super::{Order, Page, applicant_prefix, literal, page};
use biodata::Text;
use biomcp_fetch::{Leg, RequestError};
use biomcp_types::SearchName;
/// Discover exact brand or ingredient names, then try their native word fields after a zero total.
/// An applicant narrows either tier by a native sponsor_name prefix wildcard, or selects alone.
pub fn search(
    leg: &Leg<'_>,
    text: Option<&Text>,
    applicant: Option<&Text>,
    limit: u32,
    offset: u32,
    order: Order,
) -> Result<Page, RequestError> {
    let names: Vec<&str> = text.map(Text::as_str).into_iter().collect();
    let at = |step| {
        let selector = selector(&names, applicant, step);
        page(leg, &selector, order, limit, offset, None)
    };
    let exact = at(NameStep::Exact)?;
    if exact.found() || text.is_none() {
        return Ok(exact);
    }
    at(NameStep::Words)
}

/// BioMCP's own bound on one native Drugs@FDA request, so a name group stays one request.
const NAME_QUERY_MAX_BYTES: usize = 4096;

/// Which name step a Drugs@FDA search pages, chosen on its first page by the names it searches.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum NameStep {
    /// Exact brand and ingredient names.
    Exact,
    /// Word matches, after the typed name has no exact match.
    Words,
}

fn sponsor(applicant: &Text) -> String {
    let prefix = applicant_prefix(applicant);
    // An applicant of refused characters alone leaves no prefix; openFDA answers an empty phrase
    // with no matches (live, 2026-11-15), where a bare wildcard would select every sponsor.
    if prefix.is_empty() {
        return "sponsor_name:\"\"".into();
    }
    let mut term = String::from("sponsor_name:");
    for c in prefix.chars() {
        if !c.is_alphanumeric() {
            term.push('\\');
        }
        term.push(c);
    }
    term.push('*');
    term
}

/// One native selector for a name group at one step, narrowed by the applicant prefix.
fn selector(names: &[&str], applicant: Option<&Text>, step: NameStep) -> String {
    let suffix = if step == NameStep::Exact {
        ".exact"
    } else {
        ""
    };
    let names = (!names.is_empty()).then(|| {
        names
            .iter()
            .map(|name| {
                let name = literal(name);
                format!(
                    "products.brand_name{suffix}:{name} OR products.active_ingredients.name{suffix}:{name}"
                )
            })
            .collect::<Vec<_>>()
            .join(" OR ")
    });
    match (names, applicant.map(sponsor)) {
        (Some(names), Some(sponsor)) => format!("({names}) AND {sponsor}"),
        (names, sponsor) => names.or(sponsor).unwrap_or_default(),
    }
}

/// Whether one request can carry this name group.
pub fn names_fit(names: &[SearchName], applicant: Option<&Text>) -> bool {
    selector(&strs(names), applicant, NameStep::Exact).len() <= NAME_QUERY_MAX_BYTES
}

fn strs(names: &[SearchName]) -> Vec<&str> {
    names.iter().map(SearchName::as_str).collect()
}

/// Search one bounded name group in one native request; never combine per-name totals. The
/// first page takes the first step the group's names find, so every name of one drug pages the
/// same step (1420).
pub fn search_widened(
    leg: &Leg<'_>,
    names: &[SearchName],
    applicant: Option<&Text>,
    (limit, offset): (u32, u32),
    selected: Option<NameStep>,
    order: Order,
) -> (Result<Page, RequestError>, NameStep) {
    let names = strs(names);
    let at = |step| {
        page(
            leg,
            &selector(&names, applicant, step),
            order,
            limit,
            offset,
            None,
        )
    };
    if let Some(step) = selected {
        return (at(step), step);
    }
    let exact = at(NameStep::Exact);
    match &exact {
        Err(_) => return (exact, NameStep::Exact),
        Ok(page) if page.found() => return (exact, NameStep::Exact),
        Ok(_) => {}
    }
    (at(NameStep::Words), NameStep::Words)
}
fn sponsor(applicant: &Text) -> String {
    let prefix = applicant_prefix(applicant);
    // An applicant of refused characters alone leaves no prefix; openFDA answers an empty phrase
    // with no matches (live, 2026-11-15), where a bare wildcard would select every sponsor.
    if prefix.is_empty() {
        return "sponsor_name:\"\"".into();
    }
    let mut term = String::from("sponsor_name:");
    for c in prefix.chars() {
        if !c.is_alphanumeric() {
            term.push('\\');
        }
        term.push(c);
    }
    term.push('*');
    term
}

/// One native selector for a name group at one step, narrowed by the applicant prefix.
fn selector(names: &[&str], applicant: Option<&Text>, step: NameStep) -> String {
    let suffix = if step == NameStep::Exact {
        ".exact"
    } else {
        ""
    };
    let names = (!names.is_empty()).then(|| {
        names
            .iter()
            .map(|name| {
                let name = literal(name);
                format!(
                    "products.brand_name{suffix}:{name} OR products.active_ingredients.name{suffix}:{name}"
                )
            })
            .collect::<Vec<_>>()
            .join(" OR ")
    });
    match (names, applicant.map(sponsor)) {
        (Some(names), Some(sponsor)) => format!("({names}) AND {sponsor}"),
        (names, sponsor) => names.or(sponsor).unwrap_or_default(),
    }
}

/// Whether one request can carry this name group.
pub fn names_fit(names: &[SearchName], applicant: Option<&Text>) -> bool {
    selector(&strs(names), applicant, NameStep::Exact).len() <= NAME_QUERY_MAX_BYTES
}

/// Search one bounded name group in one native request; never combine per-name totals.
/// The first page takes the step the typed name alone would reach, so the group finds at least
/// what the typed name finds.
pub fn search_widened(
    leg: &Leg<'_>,
    (names, typed): (&[Text], &Text),
    applicant: Option<&Text>,
    (limit, offset): (u32, u32),
    selected: Option<NameStep>,
    order: Order,
) -> (Result<Page, RequestError>, NameStep) {
    let at = |step| {
        page(
            leg,
            &selector(names, applicant, step),
            order,
            limit,
            offset,
            None,
        )
    };
    if let Some(step) = selected {
        return (at(step), step);
    }
    let exact = at(NameStep::Exact);
    let found = match &exact {
        Err(_) => return (exact, NameStep::Exact),
        Ok(page) => page.found(),
    };
    if found && names.len() > 1 {
        let typed = std::slice::from_ref(typed);
        match page(
            leg,
            &selector(typed, applicant, NameStep::Exact),
            Order::default(),
            1,
            0,
            None,
        ) {
            Ok(page) if page.total > 0 => return (exact, NameStep::Exact),
            Ok(_) => {}
            Err(error) => return (Err(error), NameStep::Exact),
        }
    } else if found {
        return (exact, NameStep::Exact);
    }
    (at(NameStep::Words), NameStep::Words)
}
