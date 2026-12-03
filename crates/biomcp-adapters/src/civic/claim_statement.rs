use super::{Claim, vocab};
use biodata::{Concept, Direction, Statement, VariantRef};
use biomcp_types::CivicCommonStatement;

pub(super) fn common(
    row: &Claim,
    subject: &VariantRef,
    direction: Direction,
) -> Option<CivicCommonStatement> {
    let kind = row.kind.as_ref()?;
    let significance = row.significance.as_ref()?;
    let mut claim = Statement::new(
        subject.clone().into(),
        vocab::proposition(kind.as_str())?,
        row.native.classification.clone()?,
        row.native.attribution.clone(),
    );
    claim.predicate = vocab::predicate(kind.as_str(), significance.as_str());
    claim.direction = Some(direction);
    claim.strength = row.native.strength.clone();
    claim.condition = row.native.condition.as_ref().and_then(|condition| {
        condition.label.clone().map(|label| Concept {
            id: condition.id.clone(),
            label,
        })
    });
    claim.therapies = row
        .native
        .therapies
        .iter()
        .filter_map(|therapy| {
            therapy
                .label
                .clone()
                .map(|label| Concept { id: None, label })
        })
        .collect();
    claim.allele_origin = row.native.allele_origin.clone();
    claim.citations = row.native.citations.clone();
    Some(CivicCommonStatement {
        claim,
        therapy_interaction_type: row.interaction.clone(),
    })
}
