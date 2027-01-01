//! FDA's licence number joins the Purple Book to FDA's other lists of biologics (1736).
use super::{
    snapshot,
    stored::{Stored, brands, without_ending},
};
use crate::dailymed::brand::words;
use biodata::PurpleBookLicensedProduct;
use biomcp_fetch::{Leg, RequestError};
use biomcp_types::{CopyReceipt, DrugNameMatch, SourceOutcome, SourceStatus};
use std::borrow::Cow;

/// What the Purple Book prints for the center that regulates vaccines, blood, cells and genes.
const CBER: &str = "CBER";

/// The Purple Book as a source of a reply, with the copy and release its licences come from.
pub fn cited(copy: &CopyReceipt) -> SourceOutcome {
    let mut source = crate::registry::outcome(super::SPEC.source, SourceStatus::Ok);
    source.copies.push(copy.clone());
    source
}

/// One licence as FDA lists it: its number and its first presentation's names.
fn licensed(row: &Stored) -> PurpleBookLicensedProduct {
    let bla = row.row.bla.to_string();
    PurpleBookLicensedProduct::new(
        bla.strip_prefix("BLA").unwrap_or(&bla).into(),
        row.brand().into(),
        row.row.proper_name.clone(),
    )
}

/// Every licence with this proprietary or proper name, with or without the four-letter ending.
/// Spaces, hyphens and letter case don't tell two names apart, as in FDA's companion rows.
pub fn licences_named(
    leg: &Leg<'_>,
    name: &str,
) -> Result<(Vec<PurpleBookLicensedProduct>, CopyReceipt), RequestError> {
    let (rows, copy) = snapshot::roster(leg)?;
    let same = |own: Cow<'_, str>| DrugNameMatch::same_identity(&own, name);
    let find = |matches: &dyn Fn(&Stored) -> bool| {
        let mut found: Vec<_> = rows
            .iter()
            .filter(|row| matches(row))
            .map(licensed)
            .collect();
        found.dedup_by(|later, first| later.number == first.number);
        found
    };
    let mut found = find(&|row| row.names().any(same));
    if found.is_empty() {
        found = find(&|row| row.unprefixed().any(same));
    }
    Ok((found, copy))
}

/// A product the Purple Book lists under CBER, whose products Drugs@FDA leaves out.
#[derive(Clone, Debug)]
pub struct CberProduct {
    licence: PurpleBookLicensedProduct,
    asked: Option<Box<str>>,
    copy: CopyReceipt,
}

impl CberProduct {
    /// FDA's six-digit BLA number.
    pub fn number(&self) -> &str {
        &self.licence.number
    }
    /// Proprietary name, empty when FDA lists none, or the cell where FDA prints several.
    pub fn brand(&self) -> &str {
        &self.licence.brand
    }
    /// The one brand asked for, as FDA prints it; none for a proper name or a whole cell of several.
    pub fn asked_brand(&self) -> Option<&str> {
        self.asked.as_deref()
    }
    /// Whether FDA prints several brands for this licence, so that a label of the licence can be
    /// another brand's.
    pub fn several_brands(&self) -> bool {
        brands(self.brand()).nth(1).is_some()
    }
    /// The names that tell this product's labels from others: the one brand asked for where FDA
    /// prints several, else each brand of the licence and its proper name.
    pub fn label_names(&self) -> Vec<&str> {
        let several = self.several_brands();
        match self.asked_brand() {
            Some(brand) if several => vec![brand.trim()],
            _ => brands(self.brand())
                .skip(usize::from(several))
                .chain([self.proper()])
                .map(str::trim)
                .filter(|name| !name.is_empty())
                .collect(),
        }
    }
    /// Proper name.
    pub fn proper(&self) -> &str {
        &self.licence.proper
    }
    /// The Purple Book as a source of a reply that names the product.
    pub fn cited(&self) -> SourceOutcome {
        cited(&self.copy)
    }
    /// Exact licence page, independent of the available local Purple Book search.
    pub fn url(&self) -> String {
        format!(
            "{}/index.cfm?blaNo={}&event=productdetails",
            super::SPEC.base,
            self.number()
        )
    }
}

/// Every CBER licence with a published name: its proprietary name first, then its proper name, then
/// its proper name without the four-letter ending. None when another center has such a product.
pub fn cber_products(leg: &Leg<'_>, name: &str) -> Result<Vec<CberProduct>, RequestError> {
    let same = |own: &str| DrugNameMatch::same_identity(own, name);
    first_found(
        leg,
        name,
        &[
            &|row| brands(row.brand()).any(same),
            &|row| same(&row.row.proper_name),
            &|row| without_ending(&row.row.proper_name).is_some_and(|own| same(&own)),
        ],
    )
}

/// Every CBER licence whose labels a published name means: as [`cber_products`], but a proper name
/// is one name with and without its ending and however FDA sets it off, as `Prothrombin Complex
/// Concentrate (Human)` and `prothrombin complex concentrate, human-lans`.
pub fn products_with_name(leg: &Leg<'_>, name: &str) -> Result<Vec<CberProduct>, RequestError> {
    let asked = words(name);
    let same = |own: &str| DrugNameMatch::same_identity(own, name);
    let worded = |own: &str| same(own) || (!asked.is_empty() && words(own) == asked);
    first_found(
        leg,
        name,
        &[&|row| brands(row.brand()).any(same), &|row| {
            worded(&row.row.proper_name)
                || without_ending(&row.row.proper_name).is_some_and(|own| worded(&own))
        }],
    )
}

/// The licences that the first matching test finds.
fn first_found(
    leg: &Leg<'_>,
    name: &str,
    fields: &[&dyn Fn(&Stored) -> bool],
) -> Result<Vec<CberProduct>, RequestError> {
    let (rows, copy) = snapshot::centers(leg)?;
    let same = |own: &str| DrugNameMatch::same_identity(own, name);
    for field in fields {
        let mut found: Vec<&Stored> = Vec::new();
        for row in rows.iter().filter(|row| field(row)) {
            if !found.iter().any(|first| first.row.bla == row.row.bla) {
                found.push(row);
            }
        }
        if found.is_empty() {
            continue;
        }
        if found.iter().any(|row| row.center.as_deref() != Some(CBER)) {
            return Ok(Vec::new());
        }
        return Ok(found
            .into_iter()
            .map(|row| {
                let cell = row.brand();
                let asked = brands(cell)
                    .find(|own| same(own))
                    .filter(|own| *own != cell || brands(cell).nth(1).is_none())
                    .map(Into::into);
                CberProduct {
                    licence: licensed(row),
                    asked,
                    copy: copy.clone(),
                }
            })
            .collect());
    }
    Ok(Vec::new())
}

/// Every licence whose proper name has `name` in it as whole words, as `Coagulation Factor X
/// (Human)` has factor X and `Coagulation Factor XIII` has not. The words begin before FDA's first
/// comma or parenthesis: what follows tells how the product is made, as in `Coagulation Factor IX
/// (Recombinant), Albumin Fusion Protein`. None when CBER has no such product.
pub fn products_with_words(leg: &Leg<'_>, name: &str) -> Result<Vec<CberProduct>, RequestError> {
    let asked = words(name);
    if asked.is_empty() {
        return Ok(Vec::new());
    }
    let (rows, copy) = snapshot::centers(leg)?;
    let mut found: Vec<&Stored> = Vec::new();
    for row in &rows {
        let proper = &row.row.proper_name;
        let head = proper.split(['(', ',']).next().unwrap_or_default();
        let has = words(proper)
            .windows(asked.len())
            .take(words(head).len())
            .any(|own| own == asked);
        if has && !found.iter().any(|first| first.row.bla == row.row.bla) {
            found.push(row);
        }
    }
    if !found.iter().any(|row| row.center.as_deref() == Some(CBER)) {
        return Ok(Vec::new());
    }
    Ok(found
        .into_iter()
        .map(|row| CberProduct {
            licence: licensed(row),
            asked: None,
            copy: copy.clone(),
        })
        .collect())
}
