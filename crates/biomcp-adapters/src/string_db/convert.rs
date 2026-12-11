//! STRING partner rows as BioData interactions, shared by the live read and the saved-reply conversion.
use super::raw::{Partners, Row};
use biodata::{FiniteNumber, InteractionEvidence, ProteinInteraction};
use biomcp_decode::BadReply;
fn score(v: f64) -> Result<FiniteNumber, BadReply> {
    FiniteNumber::new(v).map_err(|_| BadReply)
}
fn channel(v: f64) -> Result<Option<FiniteNumber>, BadReply> {
    (v > 0.0).then(|| score(v)).transpose()
}
/// One partner row as BioData's interaction record.
pub(super) fn interaction(r: &Row) -> Result<ProteinInteraction, BadReply> {
    Ok(ProteinInteraction {
        name: crate::mapped::text(&r.preferred_name_b)?,
        string_id: crate::mapped::text(&r.string_id_b)?,
        score: score(r.score)?,
        evidence: InteractionEvidence {
            experiments: channel(r.escore)?,
            databases: channel(r.dscore)?,
            textmining: channel(r.tscore)?,
            coexpression: channel(r.ascore)?,
            neighborhood: channel(r.nscore)?,
            fusion: channel(r.fscore)?,
            cooccurrence: channel(r.pscore)?,
        },
    })
}
/// Turn a saved STRING `interaction_partners` reply into its BioData interactions, strongest
/// first, with no network. STRING's "not found" reply gives none. The reply passes the same
/// checks as a live read, and BioMCP maps each row the same way.
pub fn to_interactions(reply: &[u8]) -> Result<Vec<ProteinInteraction>, crate::ConvertError> {
    let partners: Partners = crate::convert::json(reply)?;
    partners.checked()?;
    match partners {
        Partners::Rows(rows) => Ok(rows.iter().map(interaction).collect::<Result<_, _>>()?),
        Partners::Missing(_) => Ok(Vec::new()),
    }
}
