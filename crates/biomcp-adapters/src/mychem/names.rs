//! Complete native names used by the same MyChem search source.
use super::{links::strings, raw::Component};
use biomcp_types::DrugNameMatch;
pub(super) fn name(c: &Component) -> Option<&str> {
    c.name
        .as_deref()
        .or(c.pref_name.as_deref())
        .or(c.display_name.as_deref())
        .or(c.proprietaryname.as_deref())
        .or(c.nonproprietaryname.as_deref())
}
pub(super) fn matching(rows: &[(&str, Component)], query: &str) -> Option<DrugNameMatch> {
    matching_with(rows, query, DrugNameMatch::generic_name, |c| {
        c.synonyms.as_ref().is_some_and(|v| {
            strings(v)
                .into_iter()
                .any(|s| DrugNameMatch::same_identity(s, query))
        }) || c.molecule_synonyms.iter().flatten().any(|s| {
            s.molecule_synonym
                .as_deref()
                .is_some_and(|s| DrugNameMatch::same_identity(s, query))
        })
    })
}

/// Match complete names and aliases from the reviewed projection, without salt expansion.
pub(super) fn exact_matching(rows: &[(&str, Component)], query: &str) -> Option<DrugNameMatch> {
    matching_with(rows, query, DrugNameMatch::same_identity, |c| {
        synonyms(c).any(|s| DrugNameMatch::same_identity(&s, query))
    })
}

/// Split the source's synonym fields into complete names.
pub(super) fn synonyms(c: &Component) -> impl Iterator<Item = String> + '_ {
    c.synonyms
        .as_ref()
        .map(strings)
        .unwrap_or_default()
        .into_iter()
        .flat_map(split)
        .map(str::to_owned)
        .chain(
            c.molecule_synonyms
                .iter()
                .flatten()
                .filter_map(|s| s.molecule_synonym.as_deref())
                .flat_map(split)
                .map(str::to_owned),
        )
}

pub(super) type NameMatch = fn(&[(&str, Component)], &str) -> Option<DrugNameMatch>;

fn matching_with(
    rows: &[(&str, Component)],
    query: &str,
    generic_match: fn(&str, &str) -> bool,
    synonym_match: impl Fn(&Component) -> bool,
) -> Option<DrugNameMatch> {
    let exact = |s: &str| DrugNameMatch::same_identity(s, query);
    let brand = rows.iter().any(|(_, c)| {
        let real_brand = |brand: &str| {
            exact(brand)
                && !generic_names(c)
                    .into_iter()
                    .flatten()
                    .any(|g| DrugNameMatch::same_identity(brand, g))
                && !c.generic_name.as_ref().is_some_and(|v| {
                    strings(v)
                        .into_iter()
                        .any(|g| DrugNameMatch::same_identity(brand, g))
                })
        };
        c.proprietaryname.as_deref().is_some_and(real_brand)
            || c.brand_name
                .as_ref()
                .is_some_and(|v| strings(v).into_iter().any(real_brand))
    });
    let generic = rows.iter().any(|(_, c)| {
        generic_names(c)
            .into_iter()
            .flatten()
            .any(|name| generic_match(name, query))
            || c.generic_name.as_ref().is_some_and(|v| {
                strings(v)
                    .into_iter()
                    .any(|name| generic_match(name, query))
            })
            || synonym_match(c)
    });
    DrugNameMatch::from_fields(brand, generic)
}

/// Keep rows stating the name; the page alone never decides that they describe one drug.
pub(super) fn name_records(
    page: super::raw::Page,
    leg: &biomcp_fetch::Leg<'_>,
    query: &str,
) -> Result<crate::Mapped<Vec<super::NameRecord>>, biomcp_decode::BadReply> {
    let mut problems = crate::mapped::Problems {
        source: biomcp_types::Source::Mychem,
        record: None,
        list: Vec::new(),
    };
    let mut records = Vec::new();
    let mut refusals = crate::Refusal::None;
    for hit in page.hits {
        problems.record = None;
        let Some(hit) = problems.field("_id", Some(hit)) else {
            refusals = crate::Refusal::Refused;
            continue;
        };
        problems.record = crate::mapped::record(&hit.id);
        if problems.optional("_id", Some(hit.identity())).is_none() {
            refusals = crate::Refusal::Refused;
            continue;
        }
        let (id, _, rows) = super::map::components(hit, leg, &mut problems);
        let rows = speaking(rows);
        if matching(&rows, query).is_some()
            || stated(&rows)
                .iter()
                .any(|name| DrugNameMatch::same_identity(name, query))
        {
            let names = drug_names(&rows);
            records.push(super::NameRecord {
                structure: structure(&id, &rows),
                names: names
                    .iter()
                    .map(|name| super::normalize::plain(name))
                    .filter_map(|name| problems.text("name", Some(name.as_str())))
                    .collect(),
                preferred: preferred(&rows),
                official: rows.iter().flat_map(|(_, c)| official(c)).collect(),
                id,
            });
        }
    }
    Ok(crate::Mapped {
        refusals,
        value: records,
        problems: problems.list,
    })
}
/// A product row describes a product, not the drug whose document holds it.
pub(super) fn product(component: &str) -> bool {
    matches!(component, "ndc" | "openfda")
}
/// Whether a record states a drug of its own, not only products.
pub(super) fn has_drug_rows(rows: &[(&str, Component)]) -> bool {
    rows.iter().any(|(component, _)| !product(component))
}
/// The one ingredient every product row of a product-only record names, such as pembrolizumab
/// for a KEYTRUDA package. A combination, or rows naming different ingredients, has none, so
/// only a product of one ingredient is read as that ingredient's drug record.
pub(super) fn product_ingredient(rows: &[(&str, Component)]) -> Option<String> {
    if has_drug_rows(rows) {
        return None;
    }
    let mut names = rows.iter().flat_map(|(_, c)| {
        c.nonproprietaryname
            .as_deref()
            .into_iter()
            .chain(
                c.generic_name
                    .as_ref()
                    .map(super::links::strings)
                    .unwrap_or_default(),
            )
            .flat_map(split)
    });
    let first = names.next()?;
    let combination = |name: &str| {
        let lower = name.to_ascii_lowercase();
        [",", ";", "/", "+", " and ", " with "]
            .iter()
            .any(|joint| lower.contains(joint))
    };
    (!combination(first) && names.all(|name| name.eq_ignore_ascii_case(first)))
        .then(|| first.to_ascii_lowercase())
}
/// The names of the drug itself. A product row can be a combination or a store brand, and even
/// its generic name cannot show one ingredient, so it speaks only when no drug row exists.
fn drug_names(rows: &[(&str, Component)]) -> Vec<String> {
    if rows.iter().all(|(component, _)| product(component)) {
        return stated(rows);
    }
    rows.iter()
        .filter(|(component, _)| !product(component))
        .flat_map(|row| stated(std::slice::from_ref(row)))
        .collect()
}
/// Keep the rows that may say which drug a document is. The source files each ingredient row of a
/// combination product under every ingredient's document, so on a document with drug rows of its
/// own, a product row speaks only when its generic name is that drug's.
pub(super) fn speaking(rows: Vec<(&'static str, Component)>) -> Vec<(&'static str, Component)> {
    // Each name keyed once: a record such as acetaminophen's holds thousands of product rows
    // and hundreds of names, and comparing every pair afresh took seconds (1428).
    let drug: std::collections::HashSet<String> = rows
        .iter()
        .filter(|(component, _)| !product(component))
        .flat_map(|row| stated(std::slice::from_ref(row)))
        .map(|name| DrugNameMatch::identity_key(&name))
        .collect();
    if drug.is_empty() {
        return rows;
    }
    // `generic_name`: the name itself, or the name before one trailing salt or ester word.
    let names_drug = |generic: &str| {
        drug.contains(&DrugNameMatch::identity_key(generic))
            || DrugNameMatch::salt_form_base(generic)
                .is_some_and(|base| drug.contains(&DrugNameMatch::identity_key(base)))
    };
    rows.into_iter()
        .filter(|(component, c)| {
            !product(component)
                || c.nonproprietaryname
                    .as_deref()
                    .into_iter()
                    .chain(c.generic_name.as_ref().map(strings).unwrap_or_default())
                    .flat_map(split)
                    .any(names_drug)
        })
        .collect()
}
/// The main name each source gives the row.
pub(super) fn preferred(rows: &[(&str, Component)]) -> Vec<String> {
    rows.iter()
        .flat_map(|(_, c)| {
            [
                c.name.as_deref(),
                c.pref_name.as_deref(),
                c.display_name.as_deref(),
            ]
        })
        .flatten()
        .map(str::to_owned)
        .collect()
}
/// Every name the rows state, with source values that join several names split apart.
fn stated(rows: &[(&str, Component)]) -> Vec<String> {
    rows.iter()
        .flat_map(|(_, c)| {
            generic_names(c)
                .into_iter()
                .chain([c.proprietaryname.as_deref()])
                .flatten()
                .flat_map(split)
                .map(str::to_owned)
                .chain(super::map::aliases_for(c))
        })
        .collect()
}

/// One source value may hold several names joined by a pipe.
pub(super) fn split(value: &str) -> impl Iterator<Item = &str> {
    value
        .split('|')
        .map(str::trim)
        .filter(|name| !name.is_empty())
}

/// The structure a row describes: an InChIKey's skeleton, so stereo forms of one molecule agree.
/// A row with no chemical identity of its own, such as an NDC product row, has none.
fn structure(id: &str, rows: &[(&str, Component)]) -> Option<String> {
    if let Some(skeleton) = inchikey_skeleton(id) {
        return Some(skeleton.to_owned());
    }
    rows.iter()
        .any(|(component, _)| !matches!(*component, "ndc" | "openfda"))
        .then(|| id.to_owned())
}

pub(super) fn inchikey_skeleton(id: &str) -> Option<&str> {
    let (skeleton, rest) = id.split_once('-')?;
    let (stereo, charge) = rest.split_once('-')?;
    ((skeleton.len(), stereo.len(), charge.len()) == (14, 10, 1)
        && [skeleton, stereo, charge]
            .into_iter()
            .all(|part| part.bytes().all(|c| c.is_ascii_uppercase())))
    .then_some(skeleton)
}

fn generic_names(c: &Component) -> [Option<&str>; 4] {
    [
        c.name.as_deref(),
        c.pref_name.as_deref(),
        c.display_name.as_deref(),
        c.nonproprietaryname.as_deref(),
    ]
}
/// The synonyms the source types as official.
pub(super) fn official(c: &Component) -> Vec<String> {
    c.molecule_synonyms
        .as_ref()
        .into_iter()
        .flatten()
        .filter(|s| crate::drug_sources::official_name(s.syn_type.as_deref()))
        .filter_map(|s| s.molecule_synonym.as_deref())
        .flat_map(super::names::split)
        .map(str::to_owned)
        .collect()
}
