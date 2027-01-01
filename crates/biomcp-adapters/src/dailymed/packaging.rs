//! DailyMed packaging product-name lookups for SPL sets.
use super::{LABEL_SPEC, SPEC};
use biodata::{DrugId, Text};
use biomcp_fetch::{BadReply, Freshness, Input, Leg, Read, Reply, RequestError};
use serde::Deserialize;

/// One set's packaging record; live replies of 2026-12-18 are 4 to 6 KB.
const PACKAGING: biomcp_fetch::Endpoint =
    SPEC.get("/").fresh(Freshness::Days(1)).bytes(1024 * 1024);

const PACKAGING_LABEL: biomcp_fetch::Endpoint = LABEL_SPEC
    .get("/")
    .fresh(Freshness::Days(1))
    .bytes(1024 * 1024);

#[derive(Debug, Deserialize)]
struct Packaging {
    data: PackagedSet,
}

#[derive(Debug, Deserialize)]
struct PackagedSet {
    setid: DrugId,
    products: Vec<Product>,
}

#[derive(Debug, Deserialize)]
struct Product {
    product_name: Option<Text>,
    product_name_generic: Option<Text>,
    product_code: Option<Text>,
}

impl Reply for Packaging {
    fn check(&self) -> Result<(), BadReply> {
        Ok(())
    }
}

fn packaging_with(
    leg: &Leg<'_>,
    base: &biomcp_fetch::Endpoint,
    set: &DrugId,
) -> Result<PackagedSet, RequestError> {
    let endpoint = base
        .clone()
        .with_path(format!("/dailymed/services/v2/spls/{set}/packaging.json"))
        .map_err(|_| biomcp_fetch::bad_reply(leg.spec().source, None))?;
    let found = leg
        .call(&endpoint, Input::Params(&[]), Read::<Packaging>::json())?
        .value
        .data;
    if found.setid != *set {
        return Err(biomcp_fetch::bad_reply(leg.spec().source, Some(200)));
    }
    Ok(found)
}

fn packaging(leg: &Leg<'_>, set: &DrugId) -> Result<PackagedSet, RequestError> {
    packaging_with(leg, &PACKAGING, set)
}

fn distinct_names(products: &[Product]) -> Vec<Text> {
    let mut seen: Vec<String> = Vec::new();
    let mut names = Vec::new();
    for name in products
        .iter()
        .filter_map(|product| product.product_name.as_ref())
    {
        let key = biomcp_types::DrugNameMatch::identity_key(name.as_str());
        if !key.is_empty() && !seen.contains(&key) {
            seen.push(key);
            names.push(name.clone());
        }
    }
    names
}

/// The distinct product names DailyMed publishes for one set, in publisher order.
pub fn product_names(leg: &Leg<'_>, set: &DrugId) -> Result<Vec<Text>, RequestError> {
    let found = packaging(leg, set)?;
    Ok(distinct_names(&found.products))
}

/// Whether DailyMed lists a product in this set whose brand or generic name begins with `asked`, read
/// under DailyMed's own source spec.
pub fn set_is(leg: &Leg<'_>, set: &DrugId, asked: &Text) -> Result<bool, RequestError> {
    let found = packaging_with(leg, &PACKAGING_LABEL, set)?;
    Ok(found
        .products
        .iter()
        .flat_map(|product| [&product.product_name, &product.product_name_generic])
        .flatten()
        .any(|name| super::brand::begins_with_words(name.as_str(), asked.as_str())))
}

/// The set's distinct published product names when they include the brand under the labeler code
/// of one of the product NDCs given. FDA assigns the code, the part of an NDC before its first
/// hyphen, to one firm, so a match says the set is that firm's own label of the brand.
pub fn packaged_by(
    leg: &Leg<'_>,
    set: &DrugId,
    brand: &Text,
    ndcs: &[String],
) -> Result<Option<Vec<Text>>, RequestError> {
    let found = packaging(leg, set)?;
    let labeler = |ndc: &str| {
        ndc.split_once('-')
            .map(|(code, _)| code.to_owned())
            .filter(|code| !code.is_empty())
    };
    let makers: Vec<String> = ndcs.iter().filter_map(|ndc| labeler(ndc)).collect();
    let matched = found.products.iter().any(|product| {
        product.product_name.as_ref().is_some_and(|name| {
            biomcp_types::DrugNameMatch::same_identity(name.as_str(), brand.as_str())
        }) && product
            .product_code
            .as_ref()
            .and_then(|ndc| labeler(ndc.as_str()))
            .is_some_and(|code| makers.contains(&code))
    });
    Ok(matched.then(|| distinct_names(&found.products)))
}
