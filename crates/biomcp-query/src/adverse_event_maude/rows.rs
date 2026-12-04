use biodata::{MaudeDevice, MaudeNarrative};
use biomcp_types::{AdverseEventDevice, AdverseEventNarrativeItem};
/// Preserve the complete reviewed native row without administrative fields.
pub(super) fn device(index: u32, value: MaudeDevice) -> AdverseEventDevice {
    AdverseEventDevice {
        index,
        sequence: value.sequence,
        brand_name: value.brand_name,
        generic_name: value.generic_name,
        manufacturer: value.manufacturer,
        product_code: value.product_code,
        model: value.model_number,
        catalog: value.catalog_number,
        udi_di: value.udi_di,
        udi_public: value.udi_public,
        lot_number: value.lot_number,
        device_operator: value.device_operator,
        implant_flag: value.implant_flag,
        implanted: value.implanted,
        removal_flag: value.removal_flag,
        removed: value.removed,
        device_age_text: value.device_age_text,
        expiration_date: value.expiration_date,
        availability: value.availability,
        manufacturer_evaluation: value.manufacturer_evaluation,
        device_event_id: value.device_event_id,
        received: value.received,
        other_id: value.other_id,
        combination_product_flag: value.combination_product_flag,
        third_party_service_flag: value.third_party_service_flag,
    }
}
/// Preserve the complete reviewed native row without administrative fields.
pub(super) fn narrative(index: u32, value: MaudeNarrative) -> AdverseEventNarrativeItem {
    AdverseEventNarrativeItem {
        index,
        narrative_id: value.narrative_id,
        patient_sequence: value.patient_sequence,
        r#type: value.kind_code,
        text: value.text,
    }
}
