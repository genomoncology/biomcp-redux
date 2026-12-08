//! A combination product's name resolves to its ingredients (1420 review): Percocet, Vicodin
//! and Entresto are several drugs in one product, so no one drug record is their record. The
//! reply opens the first ingredient's record, names every component, offers each as a next
//! read, and says partial.
use super::name_pages::MychemNames;
use super::named::{header_mut, unsettled_reason};
use super::products::renamed_parts;
use crate::{Ctx, Outcome};
use biodata::Text;
use biomcp_types::{DrugGet, DrugNameMatch, DrugSource, Source, SourceOutcome, Step, StepKind};

/// How a typed name joins its ingredients, as "sacubitril and valsartan" or
/// "sacubitril/valsartan".
const JOINTS: [&str; 5] = [" and ", "/", " + ", " with ", ", "];

/// Drugs@FDA rows read for a brand's products.
const ROWS: u32 = 50;

/// The combination's ingredients and every part opened at the first, when the typed name is a
/// combination product's: MyChem's product rows under it as a brand name one set of two or
/// more ingredients (`stated`), its own words join ingredient names, or every Drugs@FDA product
/// sold under it as a brand lists the same two or more ingredients.
pub(super) fn parts(
    cx: &Ctx<'_>,
    queries: &[DrugGet],
    unsettled: &mut bool,
    stated: Option<Vec<String>>,
) -> Option<Vec<Outcome>> {
    let query = queries.first()?;
    let typed = query.input();
    let (components, evidence) = match stated.or_else(|| joined(typed.as_str())) {
        Some(components) => (components, None),
        None => {
            let (components, evidence) = brand(cx, typed);
            (components?, Some(evidence))
        }
    };
    let first = components.first()?;
    let outs = renamed_parts(cx, queries, first, unsettled)?;
    let mut opened = Vec::new();
    for mut out in outs {
        let header = header_mut(&mut out.body)?;
        let resolution = header.name_resolution.as_mut()?;
        resolution.input = typed.clone();
        resolution.basis = DrugNameMatch::Brand;
        resolution.reason = Some(
            format!(
                "{typed} is a combination product of {}, so no one drug record is its own; this \
                 is {first}'s record, and the alternatives open the other ingredients.",
                listed(&components)
            )
            .into(),
        );
        resolution.alternatives = components
            .iter()
            .skip(1)
            .map(|component| Step {
                kind: StepKind::Disambiguate,
                args: vec!["get".into(), "drug".into(), component.as_str().into()].into(),
                options: Default::default(),
            })
            .collect();
        if let Some(evidence) = &evidence
            && !out.sources.iter().any(|row| row.source == evidence.source)
        {
            out.sources.push(evidence.clone());
        }
        unsettled_reason(&mut out);
        opened.push(out);
    }
    Some(opened)
}

/// The ingredients MyChem's product rows state for a brand, when the name is no record's own
/// and every row sold under it names one set of two or more (1420 review: Symbicort opened
/// budesonide, one of its two ingredients, as complete). Rows named exactly as typed speak
/// first; a brand sold only with a device word, as Combivent Respimat is, speaks through those.
pub(super) fn stated(names: &MychemNames, typed: &str) -> Option<Vec<String>> {
    if names.named() {
        return None;
    }
    let prefix = format!("{} ", typed.to_lowercase());
    let rows: Vec<&(String, String)> = names.product_rows().collect();
    let exact: Vec<&str> = rows
        .iter()
        .filter(|(brand, _)| DrugNameMatch::same_identity(brand, typed))
        .map(|(_, ingredients)| ingredients.as_str())
        .collect();
    let sold = if exact.is_empty() {
        rows.iter()
            .filter(|(brand, _)| brand.to_lowercase().starts_with(&prefix))
            .map(|(_, ingredients)| ingredients.as_str())
            .collect()
    } else {
        exact
    };
    let mut sets = sold.into_iter().map(joined);
    let first = sets.next()??;
    sets.all(|set| set.as_ref() == Some(&first))
        .then_some(first)
}

/// The ingredients a typed name joins, each as its molecule, in name order.
fn joined(typed: &str) -> Option<Vec<String>> {
    let mut parts = vec![typed.to_lowercase()];
    for joint in JOINTS {
        parts = parts
            .iter()
            .flat_map(|part| part.split(joint).map(str::to_owned).collect::<Vec<_>>())
            .collect();
    }
    let parts: Vec<String> = parts
        .iter()
        .map(|part| {
            part.trim_matches(|c: char| c == ',' || c.is_whitespace())
                .to_owned()
        })
        .filter(|part| !part.is_empty())
        .collect();
    let names = parts.len() > 1
        && parts
            .iter()
            .all(|part| part.chars().filter(char::is_ascii_alphabetic).count() > 2);
    names.then(|| molecules(parts))
}

/// Each ingredient's molecule name, sorted, so every name of one combination opens one record.
fn molecules(ingredients: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut names: Vec<String> = ingredients
        .into_iter()
        .map(|name| {
            let name = name.trim().to_lowercase();
            crate::drug::search_names::salt_base(&name).map_or_else(|| name.clone(), str::to_owned)
        })
        .collect();
    names.sort();
    names.dedup();
    names
}

/// The ingredients every Drugs@FDA product sold under this brand lists, when they are the same
/// two or more; the read's source row either way.
fn brand(cx: &Ctx<'_>, typed: &Text) -> (Option<Vec<String>>, SourceOutcome) {
    let spec = &biomcp_adapters::drugsfda::SPEC;
    let command = cx.fetch.command_deadline(cx.budget);
    let leg = cx.fetch.leg(spec, command.deadline()).fresh(cx.fresh);
    let result = biomcp_adapters::drugsfda::search_names(&leg, typed, ROWS, 0);
    let error = result.as_ref().err().copied();
    let remaining = leg.command_remaining();
    let evidence = crate::status::source(Source::Drugsfda, leg.finish(), error);
    command.finish(remaining);
    let Ok(page) = result else {
        return (None, evidence);
    };
    let mut sets =
        page.records
            .iter()
            .flat_map(|application| application.products().into_vec())
            .filter(|product| {
                product.brand_name.as_ref().is_some_and(|brand| {
                    DrugNameMatch::same_identity(brand.as_str(), typed.as_str())
                })
            })
            .map(|product| {
                molecules(
                    product
                        .active_ingredients
                        .iter()
                        .filter_map(|ingredient| ingredient.name.as_ref())
                        .map(|name| name.to_string()),
                )
            });
    let Some(first) = sets.next() else {
        return (None, evidence);
    };
    let combination = first.len() > 1 && sets.all(|set| set == first);
    (combination.then_some(first), evidence)
}

/// "a, b and c".
fn listed(names: &[String]) -> String {
    match names.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        _ => names.join(""),
    }
}

/// Whether a reply opened no drug record of its own for the typed name: it found none, asked
/// the caller to choose, failed, or opened a product row.
pub(super) fn unopened(out: &Outcome, products_only: bool) -> bool {
    products_only || header_mut(&mut out.body.clone()).is_none()
}

/// Whether a get may resolve a combination: the default identity source only.
pub(super) fn applies(query: &DrugGet) -> bool {
    query.source() == DrugSource::Mychem
}
