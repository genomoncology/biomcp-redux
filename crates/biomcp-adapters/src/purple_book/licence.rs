//! FDA's licence number joins the Purple Book to FDA's other lists of biologics (1736).
use super::{
    snapshot,
    stored::{Stored, brands, without_ending},
};
use crate::dailymed::{SplProduct, name_key};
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
    names: Vec<String>,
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
    /// Whether the product of a label document goes by a name that FDA prints for the licence: a
    /// brand, or the proper name with or without its ending and what stands in parentheses.
    pub fn is_named_as(&self, product: &SplProduct) -> bool {
        let named = |name: &String| product.is_named(name) || product.is_generic(name);
        self.names.iter().any(named)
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

/// A licence as a product, with the one brand of its cell that `name` is.
fn product(rows: &[Stored], row: &Stored, name: &str, copy: &CopyReceipt) -> CberProduct {
    let cell = row.brand();
    let asked = brands(cell)
        .find(|own| name_key(own) == name_key(name))
        .filter(|own| *own != cell || brands(cell).nth(1).is_none())
        .map(Into::into);
    let mut names = Vec::new();
    for row in rows.iter().filter(|other| other.row.bla == row.row.bla) {
        names.extend(brands(row.brand()).map(name_key));
        names.extend(proper_keys(row));
    }
    CberProduct {
        licence: licensed(row),
        asked,
        names,
        copy: copy.clone(),
    }
}

/// The proper name with and without its four-letter ending and what stands in parentheses, as
/// `Coagulation Factor X (Human)`, in the form of [`name_key`].
fn proper_keys(row: &Stored) -> Vec<String> {
    let proper = &row.row.proper_name;
    let mut keys = Vec::new();
    for form in [Some(Cow::Borrowed(&**proper)), without_ending(proper)]
        .into_iter()
        .flatten()
    {
        let mut depth = 0usize;
        let bare: String = form
            .chars()
            .filter(|c| {
                depth += usize::from(*c == '(');
                let kept = depth == 0;
                depth = depth.saturating_sub(usize::from(*c == ')'));
                kept
            })
            .collect();
        keys.extend([name_key(&form), name_key(&bare)]);
    }
    keys
}

/// Every CBER licence that a typed name names whole, and whether as a brand: a brand comes first,
/// then the proper name, which several licences can share.
pub fn cber_licences(leg: &Leg<'_>, name: &str) -> Result<(Vec<CberProduct>, bool), RequestError> {
    let (rows, copy) = snapshot::centers(leg)?;
    let key = name_key(name);
    let find = |matches: &dyn Fn(&Stored) -> bool| {
        let mut found: Vec<CberProduct> = Vec::new();
        for row in rows
            .iter()
            .filter(|row| row.center.as_deref() == Some(CBER))
        {
            if matches(row) {
                let product = product(&rows, row, name, &copy);
                if !found.iter().any(|first| first.number() == product.number()) {
                    found.push(product);
                }
            }
        }
        found
    };
    if key.is_empty() {
        return Ok((Vec::new(), false));
    }
    let own = find(&|row| brands(row.brand()).any(|brand| name_key(brand) == key));
    if !own.is_empty() {
        return Ok((own, true));
    }
    Ok((find(&|row| proper_keys(row).contains(&key)), false))
}
