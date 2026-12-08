//! A brand no openFDA label carries, by name or by its own application, such as Glucophage,
//! reads the label chosen for the ingredient its Drugs@FDA application lists, and says so; it
//! is not absent.
use crate::{Ctx, Outcome, status};
use biodata::{DrugId, Text};
use biomcp_adapters::drugsfda;
use biomcp_types::{DrugGet, DrugNameMatch, DrugSection, ReplyData, Source, SourceOutcome, Status};

/// Read the ingredient's label for a brand whose one Drugs@FDA application has no openFDA
/// label; label reads only. Only the application's products that carry the brand count, and
/// only when they agree on one ingredient list; anything else gives no fallback.
pub(super) fn read(
    cx: &Ctx<'_>,
    queries: &[DrugGet],
    application: &DrugId,
) -> Option<Vec<Outcome>> {
    let query = queries
        .first()
        .filter(|query| query.sections().contains(&DrugSection::Label))?;
    let typed = query.input();
    let command = cx.fetch.command_deadline(cx.budget);
    let leg = cx
        .fetch
        .leg(&drugsfda::SPEC, command.deadline())
        .fresh(cx.fresh);
    let page = drugsfda::get(&leg, application);
    let remaining = leg.command_remaining();
    let attempt = status::source(Source::Drugsfda, leg.finish(), page.as_ref().err().copied());
    command.finish(remaining);
    let mut lists: Vec<Vec<String>> = Vec::new();
    for record in &page.ok()?.records {
        for product in record.products().iter().filter(|product| {
            product
                .brand_name
                .as_ref()
                .is_some_and(|brand| DrugNameMatch::same_identity(brand.as_str(), typed.as_str()))
        }) {
            let mut names: Vec<String> = product
                .active_ingredients
                .iter()
                .filter_map(|i| i.name.as_ref().map(|n| n.as_str().to_uppercase()))
                .collect();
            names.sort();
            names.dedup();
            if !names.is_empty() && !lists.contains(&names) {
                lists.push(names);
            }
        }
    }
    let [names] = lists.as_slice() else {
        return None;
    };
    let ingredient = Text::new(&names.join(" AND ")).ok()?;
    if DrugNameMatch::same_identity(ingredient.as_str(), typed.as_str()) {
        return None;
    }
    let renamed = queries
        .iter()
        .map(|q| q.with_name(ingredient.clone()).ok())
        .collect::<Option<Vec<DrugGet>>>()?;
    let found = crate::drug::resolve::get_parts(cx, &renamed);
    if found.is_empty()
        || !found
            .iter()
            .all(|out| matches!(out.body, ReplyData::DrugLabel { body: Some(_), .. }))
    {
        return None;
    }
    let reason = format!(
        "No openFDA label carries the name {typed}, and none carries its Drugs@FDA application \
         {application}. That application lists {typed} with the ingredient {ingredient}, so this \
         is the label chosen for that ingredient, as `get drug \"{ingredient}\" label` gives; it \
         is not {typed}'s own label.",
    );
    Some(
        found
            .into_iter()
            .map(|out| explain(query, &reason, &attempt, out))
            .collect(),
    )
}

/// Name the typed brand on the ingredient's label, say why it opened, and mark the reply
/// partial: the brand's own label is not in openFDA.
fn explain(query: &DrugGet, reason: &str, attempt: &SourceOutcome, mut out: Outcome) -> Outcome {
    if let ReplyData::DrugLabel {
        body: Some(body), ..
    } = &mut out.body
        && let Some(resolution) = body.identity.name_resolution.as_mut()
    {
        resolution.input = query.input().clone();
        resolution.basis = DrugNameMatch::Brand;
        resolution.reason = Some(match resolution.reason.take() {
            Some(chosen) => format!("{reason} Among its labels: {chosen}").into(),
            None => reason.into(),
        });
    }
    out.sources.push(attempt.clone());
    if out.status() == Status::Complete {
        status::item(&mut out, true, false, true);
    }
    status::missing(
        &mut out,
        biodata::text!("/result/identity/name_resolution/reason"),
        Source::Drugsfda,
        None,
    );
    out
}
