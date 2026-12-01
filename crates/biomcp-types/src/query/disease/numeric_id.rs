//! Numeric concept identifiers used for disease source routing.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// A disease concept in a namespace whose local code consists of ASCII digits.
pub enum NumericDiseaseId<'a> {
    /// MONDO concept code.
    Mondo(&'a str),
    /// Disease Ontology concept code.
    Doid(&'a str),
    /// OMIM entry number.
    Omim(&'a str),
    /// Orphanet code, published with either ORPHA or Orphanet as prefix.
    Orpha(&'a str),
}

impl<'a> NumericDiseaseId<'a> {
    /// Check the namespace case-insensitively and retain the code's original digits.
    pub fn parse(id: &'a str) -> Option<Self> {
        let (prefix, code) = id.split_once(':')?;
        if code.is_empty() || !code.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        match canonical_prefix(prefix)? {
            "MONDO" => Some(Self::Mondo(code)),
            "DOID" => Some(Self::Doid(code)),
            "OMIM" => Some(Self::Omim(code)),
            "ORPHA" | "Orphanet" => Some(Self::Orpha(code)),
            _ => None,
        }
    }
}

pub(super) fn canonical_prefix(prefix: &str) -> Option<&'static str> {
    ["MONDO", "DOID", "NCIT", "OMIM", "ORPHA", "Orphanet", "HP"]
        .into_iter()
        .find(|known| known.eq_ignore_ascii_case(prefix))
}

#[cfg(test)]
mod tests {
    use super::NumericDiseaseId::{self, *};

    #[test]
    fn numeric_disease_ids_keep_zeroes_and_ignore_namespace_case() {
        for (id, expected) in [
            ("mOnDo:0001", Mondo("0001")),
            ("DoId:27", Doid("27")),
            ("omim:612207", Omim("612207")),
            ("orpha:77", Orpha("77")),
            ("Orphanet:77", Orpha("77")),
        ] {
            assert_eq!(NumericDiseaseId::parse(id), Some(expected));
        }
        for id in [
            "MONDO",
            "MONDO:",
            "MONDO:+1",
            "MONDO: 1",
            "MONDO:١",
            "MONDO:1:2",
            "HP:0001",
        ] {
            assert_eq!(NumericDiseaseId::parse(id), None, "{id}");
        }
    }
}
