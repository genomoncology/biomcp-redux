//! Construct an openFDA-compatible SPL record from a parsed DailyMed SPL XML document.
use super::Record;
use crate::native_text::NativeText;
use biodata::{DrugId, PublisherDate, Text};
use biomcp_fetch::BadReply;
use std::collections::BTreeMap;

/// Parsed DailyMed SPL XML fields ready to assemble into a shared SPL label record.
pub(crate) struct DailyMedSpl {
    pub(crate) id: DrugId,
    pub(crate) set_id: DrugId,
    pub(crate) version: Option<Text>,
    pub(crate) effective_time: Option<PublisherDate>,
    pub(crate) brand_names: Vec<NativeText>,
    pub(crate) generic_names: Vec<NativeText>,
    pub(crate) application_numbers: Vec<NativeText>,
    pub(crate) routes: Vec<NativeText>,
    pub(crate) original_packager_ndcs: Vec<NativeText>,
    pub(crate) titles: super::SplTitles,
    pub(crate) sections: BTreeMap<String, Vec<String>>,
    pub(crate) problems: Vec<biomcp_types::Problem>,
}

impl Record {
    /// Construct a DailyMed-backed SPL label record with the same section and excerpt behavior.
    pub(crate) fn from_dailymed(spl: DailyMedSpl) -> Result<Self, BadReply> {
        let non_empty = |v: Vec<NativeText>| (!v.is_empty()).then_some(v);
        let is_original = spl.original_packager_ndcs.is_empty();
        let raw = super::raw::Record {
            source: biomcp_types::Source::Dailymed,
            id: spl.id,
            set_id: spl.set_id.clone(),
            version: spl.version,
            effective_time: spl.effective_time,
            problems: spl.problems,
            openfda: super::raw::Names {
                application_number: non_empty(spl.application_numbers),
                brand_name: non_empty(spl.brand_names),
                generic_name: non_empty(spl.generic_names),
                substance_name: None,
                spl_set_id: Some(vec![spl.set_id]),
                is_original_packager: Some(vec![is_original]),
                original_packager_product_ndc: non_empty(spl.original_packager_ndcs),
                route: non_empty(spl.routes),
            },
            sections: spl.sections,
            titles: Some(spl.titles),
        };
        raw.check()?;
        Ok(Self(raw))
    }

    /// Revision date stated inside the label itself (SPL `effectiveTime`), when present.
    pub fn effective_time(&self) -> Option<&PublisherDate> {
        self.0.effective_time.as_ref()
    }

    /// Native text parts for one openFDA label heading, when present.
    pub fn section_parts(&self, heading: &str) -> Option<&[String]> {
        self.0.parts(heading)
    }

    /// Whether this SPL record carries at least one prescribing-information section.
    pub fn has_prescribing_sections(&self) -> bool {
        const CLINICAL: [&str; 15] = [
            "boxed_warning",
            "indications_and_usage",
            "dosage_and_administration",
            "dosage_forms_and_strengths",
            "contraindications",
            "warnings_and_cautions",
            "warnings",
            "precautions",
            "adverse_reactions",
            "drug_interactions",
            "use_in_specific_populations",
            "description",
            "clinical_pharmacology",
            "clinical_studies",
            "how_supplied",
        ];
        CLINICAL.iter().any(|field| self.0.parts(field).is_some())
    }

    /// Numbered SPL subsection heading enclosing `byte_offset` in `part` of `heading`, when parsed.
    pub fn subheading_at(&self, heading: &str, part: usize, byte_offset: usize) -> Option<String> {
        let parts = self.0.parts(heading)?;
        let titles = self.0.titles.as_ref()?.get(heading)?;
        super::subsection::spl_headings(parts, titles)
            .into_iter()
            .filter(|h| {
                h.part == part
                    && h.at <= byte_offset
                    && h.section_end
                        .is_none_or(|(end_part, end)| end_part == part && byte_offset <= end)
            })
            .max_by_key(|h| h.at)
            .map(|h| h.printed())
    }
}
