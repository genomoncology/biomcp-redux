use biodata::DeviceSubmission;
use biodata::{DeviceSubmissionHeader, DeviceSubmissionMetadata};
use biomcp_types::DiagnosticPmaHeader;
/// Whole supported native header fields; no application-wide claim.
pub fn header(row: &DeviceSubmission) -> Result<DiagnosticPmaHeader, biomcp_fetch::RequestError> {
    let id = format!(
        "{}{}",
        row.pma_number,
        row.supplement_number.as_ref().map_or("", |s| s.as_str())
    );
    Ok(DiagnosticPmaHeader {
        submission: DeviceSubmissionHeader::from(row),
        url: format!("https://www.accessdata.fda.gov/scripts/cdrh/cfdocs/cfPMA/pma.cfm?ID={id}")
            .parse()
            .map_err(|_| biomcp_fetch::bad_reply(biomcp_types::Source::FdaPma, Some(200)))?,
    })
}
/// Native selected-row dates, committee, product and supplement metadata.
pub fn regulatory(row: &DeviceSubmission) -> DeviceSubmissionMetadata {
    DeviceSubmissionMetadata::from(row)
}
/// Existing label splitter, with its escaped-byte fragment budget.
pub fn fragments(row: &DeviceSubmission) -> Vec<Option<String>> {
    row.ao_statement.as_deref().map_or_else(
        || vec![None],
        |text| {
            if text.is_empty() {
                vec![Some(String::new())]
            } else {
                crate::text_parts::split(text, 6144)
                    .into_iter()
                    .map(Some)
                    .collect()
            }
        },
    )
}
