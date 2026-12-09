//! A combination product's name resolves to its ingredients (1420 review): Percocet, Vicodin
//! and Entresto are several drugs in one product, so no one drug record is their record. The
//! reply opens the first ingredient's record, names every component, offers each as a next
//! read, and says partial.
use super::name_pages::MychemNames;
use super::named::{header_mut, unsettled_reason};
use super::products::{opened_drug, renamed_parts};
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
/// sold under it as a brand lists the same two or more ingredients. A brand whose Drugs@FDA
/// products all list one ingredient opens that ingredient's record, as a MyChem product row's
/// one ingredient does (1405), only when the get opened no record and Drugs@FDA's ingredient
/// opens its own; `had_record` says the get opened one, as Enhertu's biologic redirect does.
pub(super) fn parts(
    cx: &Ctx<'_>,
    queries: &[DrugGet],
    unsettled: &mut bool,
    (stated, had_record): (Option<Vec<String>>, bool),
) -> Option<Vec<Outcome>> {
    let query = queries.first()?;
    let typed = query.input();
    let joined = || joined(typed.as_str()).filter(|parts| ingredients(cx, parts));
    let (components, evidence) = match stated.or_else(joined) {
        Some(components) => (components, None),
        None => {
            let (components, evidence) = brand(cx, typed);
            (components?, Some(evidence))
        }
    };
    let first = components.first()?;
    let combination = components.len() > 1;
    if !combination && had_record {
        return None;
    }
    let outs = renamed_parts(cx, queries, first, unsettled)?;
    if !combination && !outs.iter().all(|out| opened_drug(out, first)) {
        return None;
    }
    let mut opened = Vec::new();
    for mut out in outs {
        let header = header_mut(&mut out.body)?;
        let resolution = header.name_resolution.as_mut()?;
        resolution.input = typed.clone();
        resolution.basis = DrugNameMatch::Brand;
        resolution.reason = Some(
            if combination {
                format!(
                    "{typed} is a combination product of {}, so no one drug record is its own; \
                     this is {first}'s record, and the alternatives open the other ingredients.",
                    listed(&components)
                )
            } else {
                // Only Drugs@FDA's products give one ingredient, as for Proventil HFA.
                format!(
                    "Drugs@FDA lists {typed} only as products of one ingredient, {first}, so \
                     this is {first}'s drug record, as `get drug {first}` gives."
                )
            }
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
        if combination {
            unsettled_reason(&mut out);
        }
        opened.push(out);
    }
    Some(opened)
}

/// The ingredients MyChem's product rows state for a brand, when the name is no record's own
/// and every row sold under it names one set of two or more (1420 review: Symbicort opened
/// budesonide, one of its two ingredients, as complete). Rows speak as `sold_as` says. The
/// rows of the records that state the name speak first; when they settle nothing, the rows
/// sold under it on the other records read join them, as for Excedrin Migraine, whose rows
/// MyChem files only under its ingredients' records (1428).
pub(super) fn stated(names: &MychemNames, typed: &str) -> Option<Vec<String>> {
    if names.named() {
        return None;
    }
    // A row of one ingredient joins none, so it never agrees with a combination's rows.
    let row = |(brand, ingredients): &(String, String)| {
        (brand.clone(), joined(ingredients).unwrap_or_default())
    };
    let mut rows: Vec<(String, Vec<String>)> = names.product_rows().map(row).collect();
    let combination = |rows: &[(String, Vec<String>)]| {
        sold_as(rows, typed).filter(|set: &Vec<String>| set.len() > 1)
    };
    combination(&rows)
        .or_else(|| {
            rows.extend(names.listed_rows().iter().map(row));
            combination(&rows)
        })
        .map(|set| as_records_name(set, &names.record_names(), &abbreviations(names)))
}

/// The words the product rows write in capitals inside mixed-case ingredient text, as APAP in
/// "Hydrocodone/APAP": the rows' abbreviations, lower-cased. All-capital text marks none.
fn abbreviations(names: &MychemNames) -> Vec<String> {
    names
        .sold_rows()
        .filter(|(_, text)| text.chars().any(char::is_lowercase))
        .flat_map(|(_, text)| {
            text.split(|c: char| !c.is_ascii_alphanumeric())
                .filter(|word| {
                    (2..=5).contains(&word.len()) && word.chars().all(|c| c.is_ascii_uppercase())
                })
                .map(str::to_lowercase)
                .collect::<Vec<_>>()
        })
        .collect()
}

/// The set with a component the product rows abbreviate named as its record does. MyChem files
/// a combination's rows under each ingredient's record, and Norco's rows say "Hydrocodone/APAP"
/// under the records of hydrocodone and acetaminophen; when every component but one is a record
/// read and the one left is an abbreviation the rows write, and one record is no component,
/// that record's own name is the source's name for it, so the reason never calls an
/// abbreviation an ingredient (1431 review). Aspirin, which the rows spell out, keeps its name.
fn as_records_name(mut set: Vec<String>, records: &[String], short: &[String]) -> Vec<String> {
    let records = molecules(records.iter().cloned());
    if records.len() != set.len() {
        return set;
    }
    let found = |name: &str, among: &[String]| {
        among
            .iter()
            .any(|other| DrugNameMatch::same_identity(other, name))
    };
    let unread: Vec<usize> = (0..set.len())
        .filter(|&at| set.get(at).is_some_and(|name| !found(name, &records)))
        .collect();
    let unnamed: Vec<&String> = records.iter().filter(|name| !found(name, &set)).collect();
    if let ([at], [record]) = (unread.as_slice(), unnamed.as_slice())
        && let Some(component) = set.get_mut(*at)
        && short.contains(component)
    {
        component.clone_from(record);
        set.sort();
    }
    set
}

/// The distinct ingredient sets of the products MyChem lists sold exactly as the typed name,
/// when there are two or more and the name is no record's own. MyChem's products named
/// Robitussin list dextromethorphan, guaifenesin and doxylamine or chlorpheniramine, while
/// ChEMBL names guaifenesin Robitussin; Theraflu is eleven products of different ingredients
/// (1428 review).
pub(super) fn line(names: &MychemNames, typed: &str) -> Option<Vec<Vec<String>>> {
    if names.named() {
        return None;
    }
    let mut sets: Vec<Vec<String>> = Vec::new();
    for (brand, ingredients) in names.sold_rows() {
        if !DrugNameMatch::same_identity(brand, typed) {
            continue;
        }
        // NDC rows abbreviate salts ("dextromethorphan HBr"), which the salt list does not.
        let set = molecules(split(ingredients).into_iter().map(|name| {
            name.strip_suffix(" hbr")
                .or_else(|| name.strip_suffix(" hcl"))
                .map_or_else(|| name.clone(), str::to_owned)
        }));
        if !set.is_empty() && !sets.contains(&set) {
            sets.push(set);
        }
    }
    (sets.len() > 1).then_some(sets)
}

/// A reply opened for a brand sold as products of different ingredients is `partial` unless
/// one of those products is the opened drug alone, as plain Tylenol is acetaminophen: the
/// record is then not what every product sold under the name contains, and the reason lists
/// the sets (1428 review: Robitussin opened guaifenesin as `complete`).
pub(super) fn line_reason(mut out: Outcome, typed: &str, sets: &[Vec<String>]) -> Outcome {
    // The record's own name, and on a card the names it states, as aspirin for acetylsalicylic
    // acid, so a product sold under any of them counts as the drug alone.
    let mut own: Vec<String> = match &out.body {
        biomcp_types::ReplyData::DrugCard {
            body: Some(card), ..
        } => card
            .alternate_names
            .iter()
            .chain(card.official_names.iter())
            .map(ToString::to_string)
            .collect(),
        _ => Vec::new(),
    };
    let Some(header) = header_mut(&mut out.body) else {
        return out;
    };
    own.extend(header.name.as_ref().map(ToString::to_string));
    // Only a product of one ingredient is a drug alone; a product record's own ingredient text
    // names its own set, which is one of the line's, not the line.
    let alone = own.iter().any(|name| {
        let set = molecules(split(name));
        set.len() == 1 && sets.contains(&set)
    });
    let Some(resolution) = header.name_resolution.as_mut() else {
        return out;
    };
    if alone {
        return out;
    }
    let note = line_note(typed, sets);
    resolution.reason = Some(
        match resolution.reason.take() {
            Some(earlier) => format!("{earlier} {note}"),
            None => note,
        }
        .into(),
    );
    unsettled_reason(&mut out);
    out
}

/// The reason a product line gives: the first five sets, then how many more.
fn line_note(typed: &str, sets: &[Vec<String>]) -> String {
    const SHOWN: usize = 5;
    let shown: Vec<String> = sets.iter().take(SHOWN).map(|set| listed(set)).collect();
    let more = match sets.len().saturating_sub(SHOWN) {
        0 => String::new(),
        n => format!("; and {n} more"),
    };
    format!(
        "MyChem lists products sold as {typed} with {} different sets of ingredients ({}{more}), \
         and none is this record's drug alone, so this record is not what every product sold \
         as {typed} contains.",
        sets.len(),
        shown.join("; ")
    )
}

/// The ingredient names a text joins, one or more, as written.
fn split(text: &str) -> Vec<String> {
    let mut parts = vec![text.to_lowercase()];
    for joint in JOINTS {
        parts = parts
            .iter()
            .flat_map(|part| part.split(joint).map(str::to_owned).collect::<Vec<_>>())
            .collect();
    }
    parts
        .iter()
        .map(|part| {
            part.trim_matches(|c: char| c == ',' || c.is_whitespace())
                .to_owned()
        })
        .filter(|part| !part.is_empty())
        .collect()
}

/// The ingredients a typed name joins, each as its molecule, in name order.
fn joined(typed: &str) -> Option<Vec<String>> {
    let parts = split(typed);
    let names = parts.len() > 1
        && parts
            .iter()
            .all(|part| part.chars().filter(char::is_ascii_alphabetic).count() > 2);
    names.then(|| molecules(parts))
}

/// Whether every part a typed name joins is itself an ingredient: a ChEMBL molecule, in MyChem's
/// copy, has it as its preferred name. Tylenol in "Tylenol with Codeine" is only a synonym of
/// acetaminophen's, a brand, so the name is not split and no brand is called an ingredient
/// (1426). One small read of ChEMBL's name fields per part, the one a search's name lookup
/// makes; a read that fails splits nothing.
fn ingredients(cx: &Ctx<'_>, parts: &[String]) -> bool {
    let command = cx.fetch.command_deadline(cx.budget);
    let spec = &biomcp_adapters::mychem::SPEC;
    let leg = cx.fetch.leg(spec, command.deadline()).fresh(cx.fresh);
    let rows = super::super::search_names::NAME_ROWS;
    let all = parts.iter().all(|part| {
        biomcp_adapters::mychem::chembl_names(&leg, part, rows).is_ok_and(|read| {
            read.value.molecules.iter().any(|molecule| {
                molecule
                    .preferred
                    .iter()
                    .any(|own| DrugNameMatch::same_identity(own, part))
            })
        })
    });
    let remaining = leg.command_remaining();
    leg.finish();
    command.finish(remaining);
    all
}

/// Each ingredient's molecule name, sorted, so every name of one combination opens one record.
/// A bracketed note is not part of the name: NDC rows give "Aspirin (NSAID)" (1428).
fn molecules(ingredients: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut names: Vec<String> = ingredients
        .into_iter()
        .map(|name| {
            let name = unbracketed(&name).trim().to_lowercase();
            crate::drug::search_names::salt_base(&name).map_or_else(|| name.clone(), str::to_owned)
        })
        .collect();
    names.sort();
    names.dedup();
    names
}

/// A name without its bracketed notes, as "Aspirin" for "Aspirin (NSAID)".
fn unbracketed(name: &str) -> String {
    let mut kept = String::new();
    let mut depth = 0_usize;
    for c in name.chars() {
        match c {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            _ if depth == 0 => kept.push(c),
            _ => {}
        }
    }
    kept.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The ingredients every Drugs@FDA product sold under this brand lists, when they are the same;
/// the read's source row either way.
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
    let products: Vec<_> = page
        .records
        .iter()
        .flat_map(|application| application.products().into_vec())
        .filter_map(|product| {
            let brand = product.brand_name.as_ref()?.to_string();
            let ingredients = molecules(
                product
                    .active_ingredients
                    .iter()
                    .filter_map(|ingredient| ingredient.name.as_ref())
                    .map(|name| name.to_string()),
            );
            Some((brand, ingredients))
        })
        .collect();
    (sold_as(&products, typed.as_str()), evidence)
}

/// The one ingredient set every product sold under a brand lists. Products named exactly as
/// typed speak first; a brand sold only with a strength or device word after it, as Stalevo 50,
/// Breo Ellipta and Combivent Respimat are, speaks through those. A product whose added words
/// name another ingredient or a line extension, as Fioricet W/ Codeine and Tylenol PM do, is
/// another product, not the brand.
fn sold_as(products: &[(String, Vec<String>)], typed: &str) -> Option<Vec<String>> {
    let exact: Vec<&Vec<String>> = products
        .iter()
        .filter(|(brand, _)| DrugNameMatch::same_identity(brand, typed))
        .map(|(_, set)| set)
        .collect();
    let prefix = format!("{} ", typed.to_lowercase());
    let sold: Vec<&Vec<String>> = if exact.is_empty() {
        products
            .iter()
            .filter_map(|(brand, set)| {
                let brand = brand.to_lowercase();
                let added = brand.strip_prefix(&prefix)?;
                (!adds_ingredient(added, set)).then_some(set)
            })
            .collect()
    } else {
        exact
    };
    let first = *sold.first()?;
    (!first.is_empty() && sold.iter().all(|set| *set == first)).then(|| first.clone())
}

/// Words after a brand that join another ingredient or mark a line extension that adds one.
const ADDED: [&str; 14] = [
    "w",
    "with",
    "and",
    "plus",
    "pm",
    "dm",
    "d",
    "cold",
    "sinus",
    "allergy",
    "cough",
    "congestion",
    "night",
    "nighttime",
];

/// Whether the words after a brand name add an ingredient: a joining or line-extension word, or
/// a word of one of the product's own ingredient names.
fn adds_ingredient(added: &str, ingredients: &[String]) -> bool {
    let words = |text: &str| -> Vec<String> {
        text.split(|c: char| !c.is_alphanumeric())
            .filter(|word| !word.is_empty())
            .map(str::to_lowercase)
            .collect()
    };
    let named: Vec<String> = ingredients.iter().flat_map(|name| words(name)).collect();
    added.contains(['+', '&'])
        || words(added)
            .iter()
            .any(|word| ADDED.contains(&word.as_str()) || named.contains(word))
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

#[cfg(test)]
mod tests {
    use super::{as_records_name, line_note};

    /// Theraflu's eight sets, whose saved replies left the product-line case for smaller brands
    /// of two sets (1431), still show five and count the rest.
    #[test]
    fn a_line_of_more_than_five_sets_shows_five_and_counts_the_rest() {
        let sets: Vec<Vec<String>> = (1..=8)
            .map(|n| vec![format!("drug{n}"), "acetaminophen".to_owned()])
            .collect();
        let note = line_note("Theraflu", &sets);
        assert!(note.starts_with(
            "MyChem lists products sold as Theraflu with 8 different sets of ingredients \
             (drug1 and acetaminophen; drug2 and acetaminophen; drug3 and acetaminophen; \
             drug4 and acetaminophen; drug5 and acetaminophen; and 3 more), and none"
        ));
        assert!(!line_note("Akynzeo", &sets[..2]).contains("more"));
    }

    /// Norco's product rows say "Hydrocodone/APAP"; the records they are filed under are
    /// hydrocodone's and acetaminophen's, so the reason names acetaminophen, not apap.
    #[test]
    fn an_abbreviated_component_takes_the_name_of_the_one_record_left() {
        fn owned(names: &[&str]) -> Vec<String> {
            names.iter().map(|name| (*name).to_owned()).collect()
        }
        let apap = owned(&["apap"]);
        assert_eq!(
            as_records_name(
                owned(&["apap", "hydrocodone"]),
                &owned(&["Acetaminophen", "Hydrocodone bitartrate"]),
                &apap
            ),
            owned(&["acetaminophen", "hydrocodone"])
        );
        // A record of another drug, or a count that differs, renames nothing.
        assert_eq!(
            as_records_name(
                owned(&["apap", "hydrocodone"]),
                &owned(&["Hydrocodone"]),
                &apap
            ),
            owned(&["apap", "hydrocodone"])
        );
        assert_eq!(
            as_records_name(
                owned(&["budesonide", "formoterol"]),
                &owned(&["Budesonide", "Formoterol fumarate"]),
                &apap
            ),
            owned(&["budesonide", "formoterol"])
        );
        // A name the rows spell out keeps it, though its record is named otherwise.
        assert_eq!(
            as_records_name(
                owned(&["aspirin", "butalbital", "caffeine"]),
                &owned(&["Acetylsalicylic acid", "Butalbital", "Caffeine"]),
                &apap
            ),
            owned(&["aspirin", "butalbital", "caffeine"])
        );
    }
}
