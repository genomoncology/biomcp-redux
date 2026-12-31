//! FDA's licence number joins the Purple Book to FDA's other lists of biologics (1736).
use super::{snapshot, stored::Stored};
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
    copy: CopyReceipt,
}

impl CberProduct {
    /// FDA's six-digit BLA number.
    pub fn number(&self) -> &str {
        &self.licence.number
    }
    /// Proprietary name, empty when FDA lists none.
    pub fn brand(&self) -> &str {
        &self.licence.brand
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

/// Resolve a published name to one CBER licence: its proprietary name first, then its proper name,
/// then its proper name without the four-letter ending. A name of several licences gives none.
pub fn cber_product(leg: &Leg<'_>, name: &str) -> Result<Option<CberProduct>, RequestError> {
    let (rows, copy) = snapshot::centers(leg)?;
    let fields: [fn(&Stored) -> Cow<'_, str>; 3] = [
        |row| Cow::Borrowed(row.brand()),
        |row| Cow::Borrowed(row.row.proper_name.as_ref()),
        |row| super::stored::without_ending(&row.row.proper_name).unwrap_or_default(),
    ];
    for field in fields {
        let mut matches = rows.iter().filter(|row| {
            let value = field(row);
            !value.is_empty() && DrugNameMatch::same_identity(&value, name)
        });
        if let Some(first) = matches.next() {
            let one = matches.all(|row| row.row.bla == first.row.bla);
            return Ok(
                (one && first.center.as_deref() == Some(CBER)).then(|| CberProduct {
                    licence: licensed(first),
                    copy,
                }),
            );
        }
    }
    Ok(None)
}
