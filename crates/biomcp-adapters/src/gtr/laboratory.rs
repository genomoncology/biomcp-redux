//! Map a laboratory’s registry contact and certification fields.
use super::{
    map::optional,
    raw::{XmlAddress, XmlLab},
};
use biodata::GtrTestVersion;

/// The lab's named certifications as published.
pub(super) fn certifications(
    lab: Option<&XmlLab>,
    v: &GtrTestVersion,
    problems: &mut Vec<biomcp_types::Problem>,
) -> Box<[biomcp_types::GtrLabCertification]> {
    lab.into_iter()
        .flat_map(|lab| lab.certifications.iter().flatten())
        .filter_map(|c| {
            Some(biomcp_types::GtrLabCertification {
                name: optional(&c.name, "LabCertification/Name", v, problems)?,
                number: c
                    .number
                    .as_deref()
                    .and_then(|n| optional(n, "LabCertification/Number", v, problems)),
                expiration_date: c
                    .expiration_date
                    .as_deref()
                    .and_then(|d| optional(d, "LabCertification/ExpirationDate", v, problems)),
            })
        })
        .collect()
}
/// The lab's published mailing address; absent when none of its parts is readable.
pub(super) fn address(
    a: &XmlAddress,
    v: &GtrTestVersion,
    problems: &mut Vec<biomcp_types::Problem>,
) -> Option<biomcp_types::GtrLabAddress> {
    let mut part = |value: Option<&str>, field: &str| {
        value.and_then(|x| optional(x, &format!("MailingAddress/{field}"), v, problems))
    };
    let lines: Box<[_]> = a
        .lines
        .iter()
        .flatten()
        .filter_map(|l| part(Some(&**l), "Line"))
        .collect();
    let out = biomcp_types::GtrLabAddress {
        lines,
        city: part(a.city.as_deref(), "City"),
        state: part(a.state.as_deref(), "State"),
        postcode: part(a.postcode.as_deref(), "PostCode"),
        country: part(a.country.as_deref(), "Country"),
    };
    let empty = out.lines.is_empty()
        && out.city.is_none()
        && out.state.is_none()
        && out.postcode.is_none()
        && out.country.is_none();
    (!empty).then_some(out)
}
