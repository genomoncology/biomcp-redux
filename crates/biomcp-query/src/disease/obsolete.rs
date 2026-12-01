//! Obsolete disease replies use publisher flags and stated replacement IDs.
use super::page::run;
use crate::{Ctx, Outcome, status};
use biodata::Curie;
use biomcp_adapters::ols;
use biomcp_fetch::Deadline;
use biomcp_types::{
    DiseaseCard, DiseaseGet, DiseaseOntology, Request, Source, SourceNotice, StepKind,
};

pub(crate) fn mondo_message(card: &DiseaseCard) -> Option<String> {
    message(card, "MONDO")
}

fn message(card: &DiseaseCard, publisher: &str) -> Option<String> {
    (card.obsolete == Some(true)).then(|| {
        let id = &card.returned_id;
        let names = names(card.replaced_by.as_deref().unwrap_or_default());
        if names.is_empty() {
            format!("{publisher} marks {id} obsolete and names no replacement.")
        } else {
            format!("{publisher} marks {id} obsolete and names {names} as its replacement.")
        }
    })
}

pub(super) fn card(
    out: &mut Outcome,
    query: &DiseaseGet,
    card: &DiseaseCard,
    source: Source,
) -> bool {
    let publisher = if source == Source::MyDisease {
        "MONDO"
    } else {
        "OLS"
    };
    let Some(message) = message(card, publisher) else {
        return false;
    };
    notice(out, source, message);
    steps(
        out,
        query,
        &card.returned_id,
        card.replaced_by.as_deref().unwrap_or_default(),
        source,
    );
    true
}

pub(super) fn monarch(
    cx: &Ctx<'_>,
    deadline: Deadline<'_>,
    query: &DiseaseGet,
    id: &Curie,
    out: &mut Outcome,
) {
    let ids = monarch_replacements(cx, deadline, id, out);
    let names = names(&ids);
    let message = if names.is_empty() {
        format!("Monarch marks {id} obsolete. No replacement was available.")
    } else {
        format!("Monarch marks {id} obsolete. OLS names {names} as its replacement.")
    };
    notice(out, Source::Monarch, message);
    steps(out, query, id, &ids, Source::Ols);
    status::item(out, true, false, true);
    status::missing(out, biodata::text!("/result/items"), Source::Monarch, None);
}

fn monarch_replacements(
    cx: &Ctx<'_>,
    deadline: Deadline<'_>,
    id: &Curie,
    out: &mut Outcome,
) -> Box<[Curie]> {
    let query = biodata::Text::new(id.as_str())
        .map_err(|_| biomcp_types::QueryInvalid::new(&["id"]))
        .and_then(|id| DiseaseGet::ols(id, DiseaseOntology::Mondo));
    let Some(query) = crate::next::checked(query, Source::Ols, &mut out.problems) else {
        return Box::default();
    };
    let leg = cx.fetch.leg(&ols::SPEC, deadline).fresh(cx.fresh);
    let (record, error) = match ols::get(&leg, &query) {
        Ok(record) => (record, None),
        Err(error) => (None, Some(error)),
    };
    out.sources
        .push(status::source(Source::Ols, leg.finish(), error));
    super::page::record_problem(out, &query, Source::Ols);
    let Some(record) = record else {
        return Box::default();
    };
    out.problems.extend(record.problems);
    if record.card.obsolete == Some(true) {
        record.card.replaced_by.unwrap_or_default()
    } else {
        Box::default()
    }
}

pub(super) fn notice(out: &mut Outcome, source: Source, message: String) {
    if let Some(report) = out
        .sources
        .iter_mut()
        .find(|report| report.source == source)
    {
        report.notices.push(SourceNotice::RequestGuidance {
            data_date: None,
            message: message.into(),
            retry_after_seconds: None,
        });
    }
}

fn names(ids: &[Curie]) -> String {
    ids.iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(", ")
}

fn steps(out: &mut Outcome, query: &DiseaseGet, old: &Curie, ids: &[Curie], source: Source) {
    let target = query.source().source();
    for id in ids.iter().filter(|id| *id != old) {
        if !crate::prepare::get_supported(query.source(), query.section(), id.as_str()) {
            continue;
        }
        if let Some(query) = crate::next::checked(
            query.with_replacement_id(id.clone()),
            source,
            &mut out.problems,
        ) {
            let step = crate::next::Step::new(
                StepKind::Disambiguate,
                &[target],
                run(Request::GetDisease(query)),
            );
            if !out.next.contains(&step) {
                out.next.push(step);
            }
        }
    }
}
