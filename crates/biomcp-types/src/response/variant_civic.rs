use crate::{PageInfo, SourceRecord, Statement, Text, VariantGet, VariantRef};
use serde::{Deserialize, Serialize};

/// CIViC molecular profiles with their original membership and separate source claims.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct VariantCivic {
    /// Rows in the whole section, equal to `page.total`; the count to report (1026).
    #[serde(default)]
    pub total: u64,
    /// Source profiles; on an allele join, single-variant profiles come first and the rest
    /// keep native order. Name candidates carry no attached statements.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub profiles: Box<[CivicProfile]>,
    /// Every profile holding the joined allele, in the order `profiles` pages, when more than
    /// one does; the section offset N opens entry N with its claims.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub allele_profiles: Box<[CivicProfileName]>,
    /// Disclosure bounds for this section.
    pub page: PageInfo,
    /// Continue this section without changing the input or source selectors.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next: Option<VariantGet>,
    /// When no CIViC profile has the input's name, gets for the profiles whose names start with
    /// it; offered as next steps, never read in its place (1252).
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub near: Box<[VariantGet]>,
    /// CIViC profile names `near` was chosen from; more than its length means the list was cut.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub near_total: u64,
}
fn is_zero(value: &u64) -> bool {
    *value == 0
}

/// One CIViC profile named without its claims.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct CivicProfileName {
    /// Native profile ID, usable as `civic_profile`.
    pub id: Text,
    /// Whole source profile label, including its logical expression.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<Text>,
    /// Native complex-profile flag; `false` marks a single-variant profile.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub compound: Option<bool>,
}

/// One source molecular profile, preserving compound expressions.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename = "CivicProfile_{Continuation}"))]
pub struct CivicProfile<Continuation = VariantGet> {
    /// Native profile identity and link.
    pub record: SourceRecord,
    /// Whole source profile label, including its logical expression.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<Text>,
    /// Exact source expression with native variant references.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub raw_name: Option<Text>,
    /// Checked source profile subject, independent of an allele join or a clinical claim.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subject: Option<crate::VariantRef>,
    /// Native complex-profile flag; a member match does not satisfy the whole profile.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub compound: Option<bool>,
    /// Whether a source member was joined to the requested exact identity.
    pub membership: CivicMembership,
    /// Every source member reference, without collapsing compound profiles.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub members: Box<[CivicMember]>,
    /// Native evidence count, independent of the displayed page.
    pub evidence_count: u64,
    /// Native assertion count, independent of the displayed page.
    pub assertion_count: u64,
    /// Source claims; a compound claim retains a profile subject.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub statements: Box<[CivicStatement]>,
    /// Native evidence stream and its independent continuation.
    pub evidence_page: CivicClaimPage<Continuation>,
    /// Native assertion stream and its independent continuation.
    pub assertion_page: CivicClaimPage<Continuation>,
}

/// A native CIViC member, including members without a common-model subject.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct CivicMember {
    /// Native variant identity and link.
    pub record: SourceRecord,
    /// Whole source variant label.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<Text>,
    /// Native feature label, including fusion features.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub feature: Option<Text>,
    /// Native feature identifier, distinct from the variant identifier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub feature_record: Option<crate::Curie>,
    /// Native CIViC feature type.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub feature_type: Option<CivicFeatureType>,
    /// NCI Thesaurus identifier for a Factor, when stated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ncit_id: Option<Text>,
    /// Native ISCN name for a Region variant, when stated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub iscn_name: Option<Text>,
    /// Every native notation, without selecting a transcript or repairing a spelling.
    #[serde(default, skip_serializing_if = "<[ _ ]>::is_empty")]
    pub hgvs_descriptions: Box<[Text]>,
    /// Source-qualified subject when supported by the common model.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<VariantRef>,
}

/// Native stream bounds; evidence and assertions have separate cursors.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename = "CivicClaimPage_{Continuation}"))]
pub struct CivicClaimPage<Continuation = VariantGet> {
    /// Number of native rows displayed in this stream.
    pub returned: u32,
    /// Native total for this stream.
    pub total: u64,
    /// Continue the same source candidate, profile and claim stream.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next: Option<Continuation>,
}

/// One CIViC claim with its native facts and common statement when available.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct CivicStatement {
    /// Native claim cannot be represented by the common subject or proposition model.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub statement_unmapped: bool,
    /// Common source-attributed claim.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub statement: Option<CivicCommonStatement>,
    /// Native claim facts when the common statement cannot represent the claim.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub native: Option<CivicNativeClaim>,
    /// Native claim identity, retained even when no common proposition applies.
    pub record: SourceRecord,
    /// Source claim category, without a fallback proposition.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<super::CivicKind>,
    /// Native curation state, without implying that every row is accepted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<super::CivicStatus>,
    /// Original provider direction; disputes never implies the opposite effect.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direction: Option<Text>,
    /// Original significance, including when the classification holds an AMP tier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub significance: Option<super::CivicSignificance>,
    /// Exact nullable native AMP value, including Not Applicable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amp_level: Option<Text>,
    /// Original CIViC relationship between therapies.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub therapy_interaction_type: Option<Text>,
}

impl CivicStatement {
    /// The publisher explicitly says direction does not apply.
    pub const DIRECTION_NOT_APPLICABLE: &str = "NA";

    /// Whether native facts alone leave an unresolved mapping problem.
    pub fn mapping_incomplete(&self, problems: &[crate::Problem]) -> bool {
        self.statement_unmapped
            && (self.direction.as_ref().map(Text::as_str) != Some(Self::DIRECTION_NOT_APPLICABLE)
                || problems
                    .iter()
                    .any(|problem| problem.record.as_ref() == Some(&self.record.id)))
    }
}

/// A common statement with CIViC's relationship between the listed therapies.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct CivicCommonStatement {
    /// Common source-attributed claim.
    #[serde(flatten)]
    pub claim: Statement,
    /// Original CIViC therapy relationship. COMBINATION means given together, SUBSTITUTES means each taken alone, and SEQUENTIAL means given in order.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub therapy_interaction_type: Option<Text>,
}

/// Facts as supplied by CIViC.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct CivicNativeClaim {
    /// Native classification when its source text is nonempty; significance remains on the claim.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub classification: Option<crate::Term>,
    /// Native level, when present.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub strength: Option<crate::Term>,
    /// Source disease context.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub condition: Option<CivicCondition>,
    /// Native therapies in source order.
    #[serde(default, skip_serializing_if = "<[ _ ]>::is_empty")]
    pub therapies: Box<[CivicTherapy]>,
    /// Native origin, when stated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allele_origin: Option<crate::Term>,
    /// Native publication identities.
    #[serde(default, skip_serializing_if = "<[ _ ]>::is_empty")]
    pub citations: Box<[crate::Pmid]>,
    /// Original source provenance.
    pub attribution: crate::Attribution,
}

/// Native disease fields remain independent when one value is malformed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct CivicCondition {
    /// Source DOID, without a disease-name conversion.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<biodata::Curie>,
    /// Complete source disease name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<Text>,
}
/// One native therapy member; a label does not imply a source identifier.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct CivicTherapy {
    /// Native therapy identity when requested by this source route.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<biodata::Identifier<u64>>,
    /// Complete source therapy name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<Text>,
}

biodata::wire_enum! {
    /// Identity strength of a CIViC profile lookup.
    CivicMembership {
        /// Source member identity was checked against the requested variant.
        Exact => "exact",
        /// A source member with another allele states the same protein change as the requested variant.
        Protein => "protein",
        /// Only a source name matched; no claim is attached to an allele.
        Candidate => "candidate",
        /// The caller selected the CIViC profile itself.
        Profile => "profile",
    }
}

biodata::wire_enum! {
    /// Native CIViC feature type.
    CivicFeatureType {
        /// Gene feature.
        Gene => "gene",
        /// Fusion feature.
        Fusion => "fusion",
        /// Genome-wide or molecular factor.
        Factor => "factor",
        /// Cytogenetic region.
        Region => "region",
    }
}
