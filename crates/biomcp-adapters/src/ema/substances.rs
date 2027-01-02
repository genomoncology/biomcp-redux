//! The active substances EMA's medicines file gives a brand in the brand's own row (1756).
use super::{MEDICINES, fields, is_veterinary, map};
use biodata::Text;
use biomcp_fetch::{Find, KeyKind, Leg, RequestError};
use biomcp_types::DrugNameMatch;

/// The several active substances of the human medicine EMA lists under the typed brand, as
/// EMA prints them and in its order: the values its `active_substance` field separates with
/// semicolons, in the row whose `name_of_medicine` is the brand. `None` when no row names the
/// brand, when its rows give one substance, or when rows of one name give different lists of
/// several, as no row then speaks for the name. A comma or a slash separates nothing: they
/// stand inside one substance's name, as in "doxorubicin hydrochloride, liposomal" and the
/// strain "A/Wisconsin/67/2022" (read over the file of 2026-12-31: 274 human medicines hold a
/// semicolon, and DuoPlavin's two rows give one list).
pub fn brand_substances(
    leg: &Leg<'_>,
    brand: &str,
) -> Result<crate::Mapped<Option<Box<[Text]>>>, RequestError> {
    let (rows, _) = leg.stored_rows(&MEDICINES, Find::Prefix(KeyKind::Id, ""))?;
    let mut problems = fields(None);
    let mut several: Vec<Box<[Text]>> = Vec::new();
    for row in &rows {
        let named = row
            .field("name_of_medicine")
            .and_then(Result::ok)
            .is_some_and(|name| DrugNameMatch::same_identity(name, brand));
        if !named || is_veterinary(row.record.as_str()) {
            continue;
        }
        problems.record = Some(row.record.clone());
        let substances = map::semicolon_list(row, &mut problems, "active_substance");
        if substances.len() > 1 && !several.contains(&substances) {
            several.push(substances);
        }
    }
    let value = match several.as_mut_slice() {
        [one] => Some(std::mem::take(one)),
        _ => None,
    };
    Ok(crate::Mapped {
        refusals: crate::Refusal::None,
        value,
        problems: problems.list,
    })
}
