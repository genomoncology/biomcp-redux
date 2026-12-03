//! Map registry cross-references into shared trial identifiers.
use super::Identification;
use crate::{mapped::Problems, native_text::NativeText, raw::Field};
use biodata::{Identifier, Text};

#[derive(serde::Deserialize)]
pub(super) struct SecondaryId {
    id: Option<Field<NativeText>>,
    domain: Option<Field<NativeText>>,
    #[serde(rename = "type")]
    kind: Option<Field<NativeText>>,
}

impl Identification {
    pub(super) fn secondary_ids(&mut self, problems: &mut Problems) -> Box<[Identifier<Text>]> {
        let organization = problems
            .field("orgStudyIdInfo", self.org_study_id_info.take())
            .and_then(|id| id.mapped("orgStudyIdInfo", problems));
        let aliases = problems
            .fields("secondaryIdInfos", self.secondary_id_infos.take())
            .into_vec();
        organization
            .into_iter()
            .chain(
                aliases
                    .into_iter()
                    .filter_map(|id| id.mapped("secondaryIdInfos", problems)),
            )
            .collect()
    }
}

impl SecondaryId {
    fn mapped(self, path: &str, problems: &mut Problems) -> Option<Identifier<Text>> {
        let id = problems.required_source_field(&format!("{path}.id"), self.id)?;
        let domain = problems.source_field(&format!("{path}.domain"), self.domain);
        let kind = problems.source_field(&format!("{path}.type"), self.kind);
        Some(Identifier {
            namespace: domain.or(kind).into(),
            id,
        })
    }
}
