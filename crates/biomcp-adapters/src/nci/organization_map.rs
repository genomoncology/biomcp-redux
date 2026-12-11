//! Map published organization details with rejected fields disclosed once.
use super::organization_raw::{Organization, Page};
use crate::{Mapped, mapped::Problems};
use biodata::{TrialCoordinates, TrialOrganization};
use biomcp_types::Source;
pub(super) fn page(raw: Page) -> Mapped<Vec<TrialOrganization>> {
    let mut problems = Vec::new();
    let value = raw
        .data
        .into_iter()
        .map(|row| organization(row, &mut problems))
        .collect();
    Mapped {
        refusals: crate::Refusal::None,
        value,
        problems,
    }
}

fn organization(row: Organization, problems: &mut Vec<biomcp_types::Problem>) -> TrialOrganization {
    let mut p = Problems {
        source: Source::Nci,
        record: None,
        list: Vec::new(),
    };
    let value = TrialOrganization {
        name: p.source_field("name", row.name),
        count: p.field("count", row.count),
        city: p.source_field("org_city", row.org_city),
        state_or_province: p.source_field("org_state_or_province", row.org_state_or_province),
        country: p.source_field("org_country", row.org_country),
        address_line_1: p.source_field("org_address_line_1", row.org_address_line_1),
        address_line_2: p.source_field("org_address_line_2", row.org_address_line_2),
        postal_code: p.field("org_postal_code", row.org_postal_code),
        family: p.source_field("org_family", row.org_family),
        email: p.field("org_email", row.org_email),
        fax: p.field("org_fax", row.org_fax),
        contact_name: p.source_field("contact_name", row.contact_name),
        contact_phone: p.field("contact_phone", row.contact_phone),
        contact_email: p.field("contact_email", row.contact_email),
        coordinates: p.optional(
            "org_coordinates",
            row.org_coordinates.map(|v| {
                v.value()
                    .ok_or(())
                    .and_then(|v| TrialCoordinates::new(v.0.lat, v.0.lon).map_err(|_| ()))
            }),
        ),
        va: p.optional("org_va", row.org_va.map(|v| v.value().ok_or(()))),
    };
    problems.extend(p.list);
    value
}
