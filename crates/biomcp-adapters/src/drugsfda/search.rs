//! Drugs@FDA application search by name group, applicant prefix and requested order.
use super::{Order, Page, applicant_prefix, literal, page};
use biodata::Text;
use biomcp_fetch::{Leg, RequestError};
use biomcp_types::SearchName;

/// Search a typed product name, applicant or approval window without aliases.
pub fn search(
    leg: &Leg<'_>,
    text: Option<&SearchName>,
    applicant: Option<&Text>,
    limit: u32,
    offset: u32,
    order: Order<'_>,
) -> Result<Page, RequestError> {
    let names = text.map_or(&[][..], std::slice::from_ref);
    search_widened(
        leg,
        (names, None, &[]),
        applicant,
        (limit, offset),
        None,
        order,
    )
    .0
}

fn with_empty_date(leg: &Leg<'_>, page: Result<Page, RequestError>) -> Result<Page, RequestError> {
    page.map(|mut page| {
        if page.total == 0 && page.updated.is_none() {
            page.updated = crate::openfda::date::ensure_empty(leg, &super::APPLICATION);
        }
        page
    })
}

/// BioMCP's own bound on one native Drugs@FDA request, so a name group stays one request.
const NAME_QUERY_MAX_BYTES: usize = 4096;

/// Which name step a Drugs@FDA search pages, chosen on its first page by the names it searches.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum NameStep {
    /// Product words for the typed and main names, exact matches for aliases.
    #[serde(alias = "Exact", alias = "Words")]
    Products,
    /// openFDA's own brand and generic fields, after `products` has no match.
    OpenFda,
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

/// Applications with any submission dated in the window: a superset of those first approved in
/// it, since openFDA cannot filter on one chosen submission.
fn dated(order: Order<'_>) -> String {
    let day = |date: Option<biodata::PartialDate>, (month, day): (u8, u8)| {
        date.map_or("*".into(), |d| {
            format!(
                "{:04}{:02}{:02}",
                d.year(),
                d.month().unwrap_or(month),
                d.day().unwrap_or(day)
            )
        })
    };
    format!(
        "submissions.submission_status_date:[{} TO {}]",
        day(order.approved_from, (1, 1)),
        // openFDA accepts day 31 in a shorter month (live, 2026-12-18).
        day(order.approved_to, (12, 31))
    )
}

// FDA lists different products with and without semicolons. Escape separators in
// exact aliases because openFDA refuses the literal punctuation.
fn exact_phrase(name: &str) -> String {
    if !name.contains([';', '|']) {
        return literal(name);
    }
    let escaped = name
        .replace('\\', r"\\")
        .replace('"', r#"\""#)
        .replace(';', r"\u003b")
        .replace('|', r"\u007c");
    format!("\"{escaped}\"")
}

/// The resolver puts the main names first and then the typed name, all searched as words.
fn selector(
    (names, typed, ingredients): (&[SearchName], Option<&Text>, &[String]),
    applicant: Option<&Text>,
    order: Order<'_>,
    step: NameStep,
) -> String {
    let mut terms = Vec::new();
    let mut aliases = Vec::new();
    let words = names.iter().position(|name| Some(name.text()) == typed);
    let words = words.unwrap_or_default();
    for (i, name) in names.iter().enumerate() {
        let text = name.as_str();
        if step == NameStep::OpenFda {
            let name = literal(text);
            terms.push(format!(
                "openfda.brand_name:{name} OR openfda.generic_name:{name}"
            ));
        } else if i <= words {
            let name = literal(text);
            terms.push(format!(
                "products.brand_name:{name} OR products.active_ingredients.name:{name}"
            ));
        } else {
            aliases.push(exact_phrase(text));
            let upper = text.to_ascii_uppercase();
            if upper != text {
                aliases.push(exact_phrase(&upper));
            }
        }
    }
    if !aliases.is_empty() {
        let group = aliases.join(" OR ");
        terms.push(format!(
            "products.brand_name.exact:({group}) OR products.active_ingredients.name.exact:({group})"
        ));
    }
    if step == NameStep::Products && !ingredients.is_empty() {
        let all = ingredients
            .iter()
            .map(|name| format!("products.active_ingredients.name:{}", literal(name)))
            .collect::<Vec<_>>()
            .join(" AND ");
        terms.push(format!("({all})"));
    }
    filtered(
        (!terms.is_empty()).then(|| terms.join(" OR ")),
        applicant,
        order,
    )
}

fn filtered(names: Option<String>, applicant: Option<&Text>, order: Order<'_>) -> String {
    let types = effective_types(order);
    let types = (!types.is_empty()).then(|| {
        let types: Vec<_> = types
            .iter()
            .map(|kind| format!("{}*", kind.prefix()))
            .collect();
        format!("application_number:({})", types.join(" OR "))
    });
    let filters: Vec<_> = [
        applicant.map(sponsor),
        order.by_date.then(|| dated(order)),
        types,
    ]
    .into_iter()
    .flatten()
    .collect();
    match names {
        Some(names) if filters.is_empty() => names,
        Some(names) => format!("({names}) AND {}", filters.join(" AND ")),
        None => filters.join(" AND "),
    }
}

/// Application types sent to openFDA; `--novel-drugs` keeps only NDAs and BLAs, so it drops
/// ANDAs from the native selector whenever NDA or BLA rows can match.
fn effective_types(order: Order<'_>) -> Vec<biomcp_types::LabelApplicationType> {
    use biomcp_types::LabelApplicationType::{Anda, Bla, Nda};
    if !order.novel_drugs {
        return order.application_types.to_vec();
    }
    if order.application_types.is_empty() {
        return vec![Nda, Bla];
    }
    let narrowed: Vec<_> = order
        .application_types
        .iter()
        .copied()
        .filter(|kind| *kind != Anda)
        .collect();
    if narrowed.is_empty() {
        order.application_types.to_vec()
    } else {
        narrowed
    }
}

/// Ask openFDA for its application count across all the ingredients at once.
pub fn search_ingredients(
    leg: &Leg<'_>,
    terms: String,
    applicant: Option<&Text>,
    limit: u32,
    offset: u32,
    order: Order<'_>,
) -> Result<Page, RequestError> {
    let selector = filtered(Some(terms), applicant, order);
    with_empty_date(leg, page(leg, &selector, order, limit, offset, None))
}

/// Whether one request can carry this name group.
pub fn names_fit(
    names: (&[SearchName], Option<&Text>, &[String]),
    applicant: Option<&Text>,
    order: Order<'_>,
) -> bool {
    [NameStep::Products, NameStep::OpenFda]
        .into_iter()
        .all(|step| selector(names, applicant, order, step).len() <= NAME_QUERY_MAX_BYTES)
}

/// Page the same native query throughout. Only an empty product search tries openFDA names.
pub fn search_widened(
    leg: &Leg<'_>,
    names: (&[SearchName], Option<&Text>, &[String]),
    applicant: Option<&Text>,
    (limit, offset): (u32, u32),
    selected: Option<NameStep>,
    order: Order<'_>,
) -> (Result<Page, RequestError>, NameStep) {
    let at = |step| {
        page(
            leg,
            &selector(names, applicant, order, step),
            order,
            limit,
            offset,
            None,
        )
    };
    let step = selected.unwrap_or(NameStep::Products);
    let result = at(step);
    if selected.is_some() || names.0.is_empty() || !result.as_ref().is_ok_and(|p| !p.found()) {
        return (with_empty_date(leg, result), step);
    }
    (
        with_empty_date(leg, at(NameStep::OpenFda)),
        NameStep::OpenFda,
    )
}

/// Fallback name lookup on openFDA's own brand and generic fields when `products` has no match.
pub fn search_openfda_names(
    leg: &Leg<'_>,
    text: &Text,
    limit: u32,
    offset: u32,
) -> Result<Page, RequestError> {
    let name = literal(text.as_str());
    page(
        leg,
        &format!("openfda.brand_name:{name} OR openfda.generic_name:{name}"),
        Order::default(),
        limit,
        offset,
        None,
    )
}
