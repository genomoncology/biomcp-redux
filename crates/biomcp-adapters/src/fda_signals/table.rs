//! Decode FDA's three-column quarterly table into its native records.
use super::{SPEC, decl::SOURCE, read::malformed};
use crate::{Mapped, fda_html};
use biodata::Text;
use biomcp_fetch::{Endpoint, Freshness, Leg, PathSegment, RequestError};
use biomcp_types::DrugSafetySignal;

const PAGE: Endpoint = SPEC
    .get("")
    .bytes(2 * 1024 * 1024)
    .fresh(Freshness::Days(30));

pub(super) fn page_rows(
    leg: &Leg<'_>,
    path: &str,
    quarter: &str,
    cache_only: bool,
) -> Result<Mapped<Vec<DrugSafetySignal>>, RequestError> {
    let path = path.strip_prefix(SPEC.base).unwrap_or(path);
    let segments = path
        .trim_start_matches('/')
        .split('/')
        .map(PathSegment::new)
        .collect::<Result<Vec<_>, _>>()
        .map_err(RequestError::Input)?;
    let body = fda_html::read(
        leg,
        &PAGE.clone().with_segments(&segments),
        SOURCE,
        cache_only,
    )?;
    decode(&body, path, quarter)
}

pub(super) fn decode(
    body: &str,
    path: &str,
    quarter: &str,
) -> Result<Mapped<Vec<DrugSafetySignal>>, RequestError> {
    let quarter = Text::new(quarter).map_err(|_| malformed())?;
    let url = if path.starts_with("https://") {
        Text::new(path)
    } else {
        Text::new(&format!("{}{path}", SPEC.base))
    }
    .map_err(|_| malformed())?;
    let table = fda_html::rows(body, SOURCE, url.as_str(), |[product, signal, info]| {
        product.to_ascii_lowercase().starts_with("product name")
            && signal.to_ascii_lowercase().contains("potential signal")
            && info
                .to_ascii_lowercase()
                .starts_with("additional information")
    })
    .map_err(|_| malformed())?;
    let value = table
        .value
        .into_iter()
        .map(|[product, signal, additional_information]| {
            Ok(DrugSafetySignal {
                product: crate::native_text::admit(&product.text).map_err(|_| malformed())?,
                signal: crate::native_text::admit(&signal.text).map_err(|_| malformed())?,
                additional_information: additional_information.text.into(),
                quarter: quarter.clone(),
                url: url.clone(),
            })
        })
        .collect::<Result<_, RequestError>>()?;
    Ok(Mapped {
        value,
        problems: table.problems,
        refusals: table.refusals,
    })
}
