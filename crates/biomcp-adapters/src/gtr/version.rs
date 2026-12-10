//! A GTR test-version row and the XML release's test and laboratory rows as one BioData record.
use super::laboratory::{address, certifications};
use super::row::{VersionRow, XmlLab, XmlTest};
use biodata::{
    GtrLaboratory, GtrNativeStatus, GtrTestDetails, GtrTestHeader, GtrTestVersion, Text,
};

pub(super) fn optional(
    value: &str,
    field: &str,
    v: &VersionRow,
    problems: &mut Vec<biomcp_types::Problem>,
) -> Option<Text> {
    // The retained GTR report defines empty native cells as absent (diagnostic slice field review).
    if value.is_empty() {
        return None;
    }
    crate::mapped::field_text(
        problems,
        biomcp_types::Source::Gtr,
        crate::mapped::record(&v.test_accession_ver),
        field,
        Some(crate::raw::Field::Value(value.to_owned())),
    )
}
/// The version's identity, name, laboratory, method categories and specimens.
pub(super) fn test_header(
    v: &VersionRow,
    xml: Option<&XmlTest>,
    problems: &mut Vec<biomcp_types::Problem>,
) -> GtrTestHeader {
    GtrTestHeader {
        id: v.test_accession_ver.clone(),
        name: optional(&v.lab_test_name, "lab_test_name", v, problems),
        laboratory: crate::mapped::field_code_text(
            problems,
            biomcp_types::Source::Gtr,
            crate::mapped::record(&v.test_accession_ver),
            "lab_id",
            (!v.lab_id.is_empty()).then(|| crate::raw::Field::Value(v.lab_id.to_string())),
        )
        .map(|id| GtrLaboratory {
            id,
            name: optional(&v.name_of_laboratory, "name_of_laboratory", v, problems),
            institution: optional(&v.name_of_institution, "name_of_institution", v, problems),
            state: optional(&v.facility_state, "facility_state", v, problems),
            postcode: optional(&v.facility_postcode, "facility_postcode", v, problems),
            country: optional(&v.facility_country, "facility_country", v, problems),
        }),
        method_categories: v
            .method_categories
            .split('|')
            .filter_map(|value| optional(value, "method_categories", v, problems))
            .collect(),
        specimens: xml
            .filter(|x| x.id == v.test_accession_ver)
            .into_iter()
            .flat_map(|x| x.specimens.iter().flatten())
            .filter_map(|value| optional(value, "SpecimenType", v, problems))
            .collect(),
    }
}

/// The version's flags, dates, codes and the laboratory's registry details from the XML release.
fn details(
    v: &VersionRow,
    xml: Option<&XmlTest>,
    lab: Option<&XmlLab>,
    problems: &mut Vec<biomcp_types::Problem>,
) -> GtrTestDetails {
    let lab = lab.filter(|lab| *lab.id == *v.lab_id);
    let test = xml.filter(|x| x.id == v.test_accession_ver);
    let laboratory_certifications = certifications(lab, v, problems);
    let laboratory_address = lab
        .and_then(|lab| lab.address.as_ref())
        .and_then(|a| address(a, v, problems));
    let laboratory_directors: Box<[_]> = lab
        .into_iter()
        .flat_map(|lab| lab.directors.iter().flatten())
        .filter_map(|d| optional(d, "Personnel/DisplayName", v, problems))
        .collect();
    let order_url = test
        .and_then(|t| t.order_url.as_deref())
        .and_then(|u| optional(u, "Order/URL", v, problems));
    let test_url = test
        .and_then(|t| t.test_url.as_deref())
        .and_then(|u| optional(u, "TestURL", v, problems));
    GtrTestDetails {
        native_status: GtrNativeStatus {
            now_current: v.now_current.clone(),
            test_current: v.test_current.clone(),
            test_public: v.test_public.clone(),
            laboratory_current: v.laboratory_current.clone(),
            laboratory_public: v.laboratory_public.clone(),
        },
        last_touch_date: optional(&v.last_touch_date, "last_touch_date", v, problems),
        test_create_date: optional(&v.test_create_date, "test_create_date", v, problems),
        test_deletion_date: v.test_deletion_date.clone(),
        manufacturer_test_name: v.manufacturer_test_name.clone(),
        test_development: v.test_development.clone(),
        lab_test_id: v.lab_test_id.clone(),
        test_order_code: v.test_order_code.clone(),
        clia_number: v.clia_number.clone(),
        state_licenses: v.state_licenses.clone(),
        state_license_numbers: v.state_license_numbers.clone(),
        laboratory_certifications,
        laboratory_address,
        laboratory_directors,
        order_url,
        test_url,
    }
}
/// The BioData test version for a report row, with the XML release's test and laboratory rows.
pub(super) fn version(
    v: &VersionRow,
    xml: Option<&XmlTest>,
    lab: Option<&XmlLab>,
    problems: &mut Vec<biomcp_types::Problem>,
) -> GtrTestVersion {
    GtrTestVersion {
        header: test_header(v, xml, problems),
        details: details(v, xml, lab, problems),
        genes: v.genes.clone(),
        condition_identifiers: v.condition_identifiers.clone(),
        indication_types: v.indication_types.clone(),
        inheritances: v.inheritances.clone(),
        methods: v.methods.clone(),
        platforms: v.platforms.clone(),
        drug_responses: v.drug_responses.clone(),
    }
}
