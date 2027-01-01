//! The monthly CSV omits the regulating center. The advanced search table publishes it.
use super::stored::{brands, without_ending};
use biodata::PartialDate;
use biomcp_decode::BadReply;
use biomcp_types::DrugNameMatch;

const TABLE: &str = include_str!("cber.tsv");

/// Date the shipped advanced-search results were captured.
pub fn cber_capture_date() -> Result<PartialDate, BadReply> {
    TABLE
        .lines()
        .next()
        .and_then(|line| line.strip_prefix("# captured "))
        .ok_or(BadReply)?
        .parse()
        .map_err(|_| BadReply)
}

/// One row of the shipped list: the BLA number, proprietary name and proper name.
#[derive(Clone, Copy)]
struct Row {
    number: &'static str,
    brand: &'static str,
    proper: &'static str,
}

fn rows() -> impl Iterator<Item = Row> + Clone {
    TABLE.lines().filter_map(|line| {
        let (number, names) = line.split_once('\t')?;
        let (brand, proper) = names.split_once('\t')?;
        Some(Row {
            number,
            brand,
            proper,
        })
    })
}

/// A product listed under CBER in FDA's Purple Book: a copyable handle on one row of the shipped
/// list, which the drug-name resolver passes by value; `record` gives the row as BioData's.
#[derive(Clone, Copy, Debug)]
pub struct CberProduct {
    /// Position of the product's row in the shipped list.
    index: usize,
    asked: Option<&'static str>,
}

impl CberProduct {
    fn row(self) -> Row {
        rows().nth(self.index).unwrap_or(Row {
            number: "",
            brand: "",
            proper: "",
        })
    }
    /// FDA's six-digit BLA number.
    pub fn number(self) -> &'static str {
        self.row().number
    }
    /// Proprietary name when it identifies this center, or the cell where FDA prints several.
    pub fn brand(self) -> &'static str {
        self.row().brand
    }
    /// The one brand asked for, as FDA prints it; none for a proper name or a whole cell of several.
    pub fn asked_brand(self) -> Option<&'static str> {
        self.asked
    }
    /// Whether FDA prints several brands for this licence, so that a label of the licence can be
    /// another brand's.
    pub fn several_brands(self) -> bool {
        brands(self.brand()).nth(1).is_some()
    }
    /// Proper name when it identifies this center.
    pub fn proper(self) -> &'static str {
        self.row().proper
    }
    /// The row as BioData's licence list row.
    pub fn record(self) -> biodata::PurpleBookLicensedProduct {
        let row = self.row();
        biodata::PurpleBookLicensedProduct::new(
            row.number.into(),
            row.brand.into(),
            row.proper.into(),
        )
    }
    /// Exact licence page, independent of the available local Purple Book search.
    pub fn url(self) -> String {
        format!(
            "{}/index.cfm?blaNo={}&event=productdetails",
            super::SPEC.base,
            self.number()
        )
    }
}

/// Resolve a published name to one CBER licence: its proprietary name first, then its proper name,
/// then its proper name without the four-letter ending.
pub fn cber_product(name: &str) -> Option<CberProduct> {
    let indexed = rows().enumerate();
    let same = |own: &str| DrugNameMatch::same_identity(own, name);
    let fields: [&dyn Fn(&Row) -> bool; 3] = [
        &|row| brands(row.brand).any(same),
        &|row| !row.proper.is_empty() && same(row.proper),
        &|row| without_ending(row.proper).is_some_and(|own| same(&own)),
    ];
    for field in fields {
        let mut matches = indexed.clone().filter(|(_, row)| field(row));
        if let Some((index, first)) = matches.next() {
            return matches
                .all(|(_, row)| row.number == first.number)
                .then(|| CberProduct {
                    index,
                    asked: brands(first.brand)
                        .find(|own| same(own))
                        .filter(|own| *own != first.brand || brands(first.brand).nth(1).is_none()),
                });
        }
    }
    None
}
