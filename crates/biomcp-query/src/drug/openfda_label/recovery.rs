//! Recover the current set from DailyMed after an openFDA index miss.
use super::{SOURCE, currency};
use crate::drug::{resolve::within, selected_as};
use crate::{Ctx, Outcome};
use biodata::Text;
use biomcp_adapters::dailymed::Filter;
use biomcp_types::DrugGet;

pub(in crate::drug) fn recover(
    cx: &Ctx<'_>,
    queries: &[DrugGet],
    filter: Filter<'_>,
    discovery: &mut Outcome,
) -> Option<Vec<Outcome>> {
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    let leg = cx
        .fetch
        .leg(&biomcp_adapters::dailymed::SPEC, deadline)
        .fresh(cx.fresh);
    let listing = currency::current(&leg, filter);
    let remaining = deadline.remaining();
    command.finish(remaining);
    let rows = match listing {
        Ok(Some(rows)) => rows,
        Ok(None) | Err(_) => {
            currency::guide(discovery, currency::UNCHECKED);
            return None;
        }
    };
    let [current] = rows.as_slice() else {
        return None;
    };
    let mut parts = match selected_as(&within(cx, remaining), queries, &current.setid) {
        Ok(parts) => parts,
        Err(error) => {
            currency::guide(
                discovery,
                format!("Could not read DailyMed's current set ({error})."),
            );
            return None;
        }
    };
    for part in &mut parts {
        let Some(header) = currency::identity(&mut part.body) else {
            currency::guide(
                discovery,
                format!(
                    "DailyMed lists current set {}, but openFDA did not supply its label.",
                    current.setid
                ),
            );
            return None;
        };
        match filter {
            Filter::Name(name) => header.name = Some(name.clone()),
            Filter::Application(id) => {
                let application =
                    crate::next::checked(Text::new(&id.to_string()), SOURCE, &mut part.problems)?;
                header.application_numbers = vec![application].into();
                if header.name.is_none()
                    && let Some((name, _)) = current.title.as_str().split_once(" (")
                {
                    header.name = crate::next::checked(Text::new(name), SOURCE, &mut part.problems);
                }
            }
            Filter::Set(_) => return None,
        }
        let revision = currency::revision(header, current.spl_version);
        currency::guide(part, "DailyMed identifies this as the current label set.");
        if let Some(revision) = revision {
            currency::guide(part, revision);
        }
    }
    Some(parts)
}
