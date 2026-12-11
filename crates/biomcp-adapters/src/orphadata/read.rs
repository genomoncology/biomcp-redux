//! Stored Orphadata rows mapped into one epidemiology item per Orphanet disorder.
use super::bundle::{AGES, PREVALENCE, SPEC};
use super::raw::{Native, NativePrevalence};
use crate::mapped::Problems;
use biodata::{Attribution, Curie};
use biodata::{OrphanetEpidemiology, OrphanetPrevalence};
use biomcp_fetch::{Find, InputError, KeyKind, Leg, RequestError, SetRow};
use biomcp_types::{OrphadataExportAttributions, OrphanetEpidemiologyItem};

/// The ORPHAcode of an Orphanet identifier in any of its common spellings.
pub fn orpha_code(id: &str) -> Option<&str> {
    match biomcp_types::NumericDiseaseId::parse(id)? {
        biomcp_types::NumericDiseaseId::Orpha(code) => Some(code),
        _ => None,
    }
}

/// Read the stored estimates, onset and inheritance for each Orphanet code, in request order.
/// A code absent from both files has no item. Return the selected copy's acquisition time.
pub fn epidemiology(
    leg: &Leg<'_>,
    ids: &[Curie],
) -> Result<(crate::Mapped<Vec<OrphanetEpidemiologyItem>>, Option<i64>), RequestError> {
    let mut codes: Vec<&str> = Vec::new();
    for code in ids.iter().filter_map(|id| orpha_code(id.as_str())) {
        if !codes.contains(&code) {
            codes.push(code);
        }
    }
    let mut mapped = crate::Mapped {
        value: Vec::new(),
        problems: Vec::new(),
        refusals: crate::Refusal::None,
    };
    if codes.is_empty() {
        return Ok((mapped, None));
    }
    let keys: Vec<String> = codes.iter().map(|code| Native::key(code)).collect();
    let keys: Vec<&str> = keys.iter().map(String::as_str).collect();
    let (rows, info) = super::bundle::read(leg, Find::AnyExact(KeyKind::Id, &keys))?;
    for code in codes {
        let rows: Vec<&SetRow<Native>> = rows
            .iter()
            .filter(|r| r.value.code.as_deref() == Some(code))
            .collect();
        if !rows.is_empty() {
            let id: Curie = Native::key(code)
                .parse()
                .map_err(|_| RequestError::Input(InputError::Serialization))?;
            mapped.value.push(item(id, &rows, &mut mapped.problems));
        }
    }
    Ok((mapped, info.retrieved_at))
}

fn item(
    id: Curie,
    rows: &[&SetRow<Native>],
    problems: &mut Vec<biomcp_types::Problem>,
) -> OrphanetEpidemiologyItem {
    let mut cx = Problems {
        source: SPEC.source,
        record: crate::mapped::record(&id),
        list: Vec::new(),
    };
    let part = |name: &str| rows.iter().find(|r| &*r.part == name).map(|r| &r.value);
    let prevalence = part(PREVALENCE);
    let ages = part(AGES);
    let first = prevalence.or(ages);
    let exports = OrphadataExportAttributions {
        prevalence: prevalence.map(|row| file_attribution(Some(row), &mut cx)),
        onset_and_inheritance: ages.map(|row| file_attribution(Some(row), &mut cx)),
    };
    let mut attribution = exports
        .prevalence
        .clone()
        .or_else(|| exports.onset_and_inheritance.clone())
        .unwrap_or_else(|| file_attribution(None, &mut cx));
    if let (Some(prevalence), Some(ages)) = (&exports.prevalence, &exports.onset_and_inheritance)
        && (prevalence.version.is_none() || prevalence.version != ages.version)
    {
        attribution.version = None;
        attribution.release = None;
    }
    let epidemiology = OrphanetEpidemiology {
        label: cx.text("Name", first.and_then(|r| r.name.as_deref())),
        disorder_type: cx.text(
            "DisorderType",
            first.and_then(|r| r.disorder_type.as_deref()),
        ),
        prevalence: prevalence
            .into_iter()
            .flat_map(|r| &r.prevalence)
            .map(|row| estimate(row, &mut cx))
            .collect(),
        onset: ages
            .into_iter()
            .flat_map(|r| &r.onset)
            .filter_map(|v| cx.text("AverageAgeOfOnset", Some(v)))
            .collect(),
        inheritance: ages
            .into_iter()
            .flat_map(|r| &r.inheritance)
            .filter_map(|v| cx.text("TypeOfInheritance", Some(v)))
            .collect(),
        attribution,
        id,
    };
    problems.extend(cx.list);
    OrphanetEpidemiologyItem {
        epidemiology,
        export_attributions: Some(exports),
        notice: super::bundle::NOTICE.into(),
    }
}
fn file_attribution(row: Option<&Native>, cx: &mut Problems) -> Attribution {
    Attribution {
        approved: None,
        published: None,
        source: SPEC.source.text(),
        record: cx.record.clone(),
        version: cx.text("JDBOR.version", row.and_then(|r| r.version.as_deref())),
        release: cx.text("JDBOR.date", row.map(|r| r.date.as_str())),
        submitter: None,
        evaluated: None,
        url: None,
    }
}

fn estimate(row: &NativePrevalence, cx: &mut Problems) -> OrphanetPrevalence {
    // A class-only estimate has no mean value; the file writes 0.0 in its place.
    let class_only = row.qualification.as_deref() == Some("Class only");
    let value = row
        .value
        .as_deref()
        .filter(|v| !(class_only && *v == "0.0"));
    OrphanetPrevalence {
        id: cx.text("Prevalence.id", row.id.as_deref()),
        kind: cx.text("PrevalenceType", row.kind.as_deref()),
        qualification: cx.text("PrevalenceQualification", row.qualification.as_deref()),
        class: cx.text("PrevalenceClass", row.class.as_deref()),
        value: cx.text("ValMoy", value),
        geography: cx.text("PrevalenceGeographic", row.geography.as_deref()),
        source: cx.text("Source", row.source.as_deref()),
        // PubMed IDs end an underscore-separated part as `NNNN[PMID]`, sometimes spaced or
        // after a label, such as `18442953 [PMID]` or `Source: 33080481[PMID]`.
        pmids: row
            .source
            .iter()
            .flat_map(|source| source.split('_'))
            .filter_map(|part| part.trim().strip_suffix("[PMID]"))
            .filter_map(|id| id.trim_end().rsplit(|c: char| !c.is_ascii_digit()).next())
            .filter(|id| !id.is_empty())
            .filter_map(|id| cx.checked_text("Source", Some(id)))
            .collect(),
        validation: cx.text("PrevalenceValidationStatus", row.validation.as_deref()),
    }
}
