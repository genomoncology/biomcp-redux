//! A brand no openFDA label carries, such as Glucophage, reads the label chosen for the
//! ingredient Drugs@FDA lists under that brand, and says so; it is not absent.
use crate::{Ctx, Outcome, status};
use biodata::Text;
use biomcp_adapters::drugsfda;
use biomcp_types::{DrugGet, DrugNameMatch, ReplyData, Source, SourceOutcome, Status};

/// The ingredient a brand's Drugs@FDA applications list, and the applications that list it.
#[derive(Debug)]
pub(super) struct Ingredient {
    name: Text,
    applications: Vec<String>,
    attempt: SourceOutcome,
}

/// Look the brand up in Drugs@FDA. Only applications whose own product carries the brand
/// count, and only when they agree on one ingredient list; anything else gives no fallback.
/// A Drugs@FDA failure is kept on `discovery`, so the reply says the fallback was not checked.
pub(super) fn ingredient(
    cx: &Ctx<'_>,
    query: &DrugGet,
    discovery: &mut Outcome,
) -> Option<Ingredient> {
    let typed = query.input();
    let command = cx.fetch.command_deadline(cx.budget);
    let leg = cx
        .fetch
        .leg(&drugsfda::SPEC, command.deadline())
        .fresh(cx.fresh);
    let page = drugsfda::search_names(&leg, typed, 50, 0);
    let remaining = leg.command_remaining();
    let attempt = status::source(Source::Drugsfda, leg.finish(), page.as_ref().err().copied());
    command.finish(remaining);
    let Ok(page) = page else {
        discovery.sources.push(attempt);
        return None;
    };
    let mut lists: Vec<Vec<String>> = Vec::new();
    let mut applications = Vec::new();
    for record in &page.records {
        if record.name_rank(typed.as_str()).map(|(name, ..)| name) != Some(0) {
            continue;
        }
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
        applications.push(record.header().id.to_string());
    }
    let [names] = lists.as_slice() else {
        return None;
    };
    let name = Text::new(&names.join(" AND ")).ok()?;
    if DrugNameMatch::same_identity(name.as_str(), typed.as_str()) {
        return None;
    }
    Some(Ingredient {
        name,
        applications,
        attempt,
    })
}

impl Ingredient {
    /// The same requests under the ingredient's name.
    pub(super) fn queries(&self, queries: &[DrugGet]) -> Option<Vec<DrugGet>> {
        queries
            .iter()
            .map(|q| q.with_name(self.name.clone()).ok())
            .collect()
    }

    /// Name the typed brand on the ingredient's label, say why it opened, and mark the reply
    /// partial: the brand's own label is not in openFDA.
    pub(super) fn explain(&self, query: &DrugGet, mut out: Outcome) -> Outcome {
        let typed = query.input().as_str();
        let reason = format!(
            "No openFDA label carries the name {typed}. Drugs@FDA lists {typed} ({}) with the \
             ingredient {}, so this is the label chosen for that ingredient, as `get drug \"{}\" \
             label` gives; it is not {typed}'s own label.",
            self.applications.join(", "),
            self.name,
            self.name,
        );
        let header = match &mut out.body {
            ReplyData::DrugLabel {
                body: Some(body), ..
            } => Some(&mut body.identity),
            ReplyData::DrugCard {
                body: Some(body), ..
            } => Some(&mut body.header),
            _ => None,
        };
        let mut named = false;
        if let Some(resolution) = header.and_then(|header| header.name_resolution.as_mut()) {
            resolution.input = query.input().clone();
            resolution.basis = DrugNameMatch::Brand;
            resolution.reason = Some(match resolution.reason.take() {
                Some(chosen) => format!("{reason} Among its labels: {chosen}").into(),
                None => reason.into(),
            });
            named = true;
        }
        out.sources.push(self.attempt.clone());
        if named {
            if out.status() == Status::Complete {
                status::item(&mut out, true, false, true);
            }
            let at = if matches!(out.body, ReplyData::DrugCard { .. }) {
                biodata::text!("/result/header/name_resolution/reason")
            } else {
                biodata::text!("/result/identity/name_resolution/reason")
            };
            status::missing(&mut out, at, Source::Drugsfda, None);
        }
        out
    }
}
