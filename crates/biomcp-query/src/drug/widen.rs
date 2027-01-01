//! A drug search that widens its typed name: the names are looked up once, kept with the chosen
//! discovery step for later pages, and named in one notice on the searched source.
use crate::{Ctx, Outcome, drug::search_names, source_snapshot};
use biomcp_fetch::{Deadline, RequestError};
use biomcp_types::{DrugSearch, Paged, ReplyData, Request, SearchName, SourceNotice, StepKind};
use serde::{Deserialize, Serialize, de::DeserializeOwned};

#[derive(Serialize, Deserialize)]
#[serde(bound(serialize = "S: Serialize", deserialize = "S: DeserializeOwned"))]
pub(super) struct Saved<S> {
    pub(super) names: Vec<SearchName>,
    /// All ingredients required together by the Drugs@FDA product query.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(super) ingredients: Vec<String>,
    sources: Vec<biomcp_types::SourceOutcome>,
    problems: Vec<biomcp_types::Problem>,
    /// Why the typed name stayed as typed, for the one notice on the searched source.
    unsettled: Vec<String>,
    /// A name lookup failed and no later source gave names, so the search may miss records.
    #[serde(default)]
    pub(super) unfinished: bool,
    /// Each stated name left out with its short reason, for the same notice.
    left_out: Vec<String>,
    /// The discovery step chosen on the first page, for sources with more than one, or the order
    /// a recall search's pages follow.
    pub(super) step: Option<S>,
    /// The provider refused the widened request, so the search kept the typed name alone.
    rejected: bool,
}

impl<S> Saved<S> {
    pub(super) fn omit_ingredients(&mut self) {
        self.ingredients.clear();
        self.unfinished = true;
        self.left_out
            .push("combination ingredients exceed the query size limit".into());
    }

    /// Keep the typed name alone for this and later pages, after the provider refused the group.
    pub(super) fn reject(&mut self, query: &DrugSearch) {
        self.names = query
            .query()
            .map(search_names::as_typed)
            .into_iter()
            .collect();
        if !self.ingredients.is_empty() {
            self.ingredients.clear();
            self.unfinished = true;
        }
        self.rejected = true;
        self.step = None;
    }
}

fn namespace(query: &DrugSearch) -> String {
    format!("{}-drug-names", query.source())
}

/// How a drug search starts.
pub(super) enum Start<S> {
    /// Search the typed name as before.
    Typed,
    /// Search these names.
    Widened(Saved<S>),
    /// The reply is already final.
    Answered,
}

/// Start a widened search when the query widens and its source can run.
pub(super) fn begin<'a, S: Serialize + DeserializeOwned>(
    cx: &Ctx<'a>,
    query: &DrugSearch,
    deadline: &mut Deadline<'a>,
    fits: impl Fn(&[SearchName]) -> bool,
    out: &mut Outcome,
) -> Start<S> {
    if !query.widens_drug_names()
        || (query.name_snapshot().is_none() && cx.fetch.disabled(query.source().source()))
        || !query
            .query()
            .is_some_and(|typed| fits(&[search_names::as_typed(typed)]))
    {
        return Start::Typed;
    }
    match prepare(cx, query, deadline, fits) {
        Ok(Some(saved)) => Start::Widened(saved),
        Ok(None) => {
            missing(query, out);
            Start::Answered
        }
        Err(error) => {
            out.local = Some(error);
            Start::Answered
        }
    }
}

/// Read the first page's names from a continuation, or look them up for a first page.
/// `fits` says whether one native request can carry a name group.
pub(super) fn prepare<'a, S: Serialize + DeserializeOwned>(
    cx: &Ctx<'a>,
    query: &DrugSearch,
    deadline: &mut Deadline<'a>,
    fits: impl Fn(&[SearchName]) -> bool,
) -> Result<Option<Saved<S>>, RequestError> {
    if let Some(token) = query.name_snapshot() {
        let key = source_snapshot::key(&namespace(query), &query.restart())?;
        let saved: Option<Saved<S>> = source_snapshot::read(cx, &key, token.as_str(), *deadline)?;
        return Ok(saved.filter(|saved| fits(&saved.names)));
    }
    Ok(Some(resolve(cx, query, deadline, fits)))
}

fn resolve<'a, S>(
    cx: &Ctx<'a>,
    query: &DrugSearch,
    deadline: &mut Deadline<'a>,
    fits: impl Fn(&[SearchName]) -> bool,
) -> Saved<S> {
    let found = search_names::gather(
        cx,
        deadline,
        query.query(),
        query.source().source(),
        Vec::new(),
        fits,
    );
    let mut names = found.names;
    if names.is_empty() {
        names.extend(query.query().map(search_names::as_typed));
    }
    let ingredients = match found.scope {
        super::ingredients::IngredientScope::Combination(parts)
            if query.source() == biomcp_types::DrugSource::Drugsfda =>
        {
            parts
        }
        _ => Vec::new(),
    };
    Saved {
        names,
        ingredients,
        sources: found.sources,
        problems: found.problems,
        unsettled: found.unsettled,
        unfinished: found.failed,
        left_out: found.left_out,
        step: None,
        rejected: false,
    }
}

/// Look up a typed name that found nothing once more as ingredients, its hyphens and semicolons
/// read as the slash the lookup splits at. `None` unless the lookup settles on a combination, or
/// fails and so leaves the miss unsettled.
pub(super) fn separated<'a, S>(
    cx: &Ctx<'a>,
    query: &DrugSearch,
    deadline: &mut Deadline<'a>,
    fits: impl Fn(&[SearchName]) -> bool,
    problems: &mut Vec<biomcp_types::Problem>,
) -> Option<Saved<S>> {
    let typed = query.query()?.as_str();
    if query.name_snapshot().is_some() || !typed.contains([';', '-']) {
        return None;
    }
    let parts: Vec<_> = typed
        .split([';', '-'])
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .collect();
    let source = query.source();
    let text = crate::next::checked(
        biodata::Text::new(&parts.join("/")),
        source.source(),
        problems,
    )?;
    let query = crate::next::checked(
        DrugSearch::named(text, source, query.limit()),
        source.source(),
        problems,
    )?;
    let saved = resolve(cx, &query, deadline, fits);
    (saved.unfinished || !saved.ingredients.is_empty()).then_some(saved)
}

/// Give later pages the first page's names and step through a snapshot token.
pub(super) fn retain<S: Serialize>(
    cx: &Ctx<'_>,
    query: &DrugSearch,
    saved: Option<&Saved<S>>,
    deadline: Deadline<'_>,
    success: bool,
    out: &mut Outcome,
) -> DrugSearch {
    let Some(saved) = saved.filter(|_| success && query.name_snapshot().is_none()) else {
        return query.clone();
    };
    let result = source_snapshot::key(&namespace(query), &query.restart()).and_then(|key| {
        let mut admitted: Vec<_> = saved
            .sources
            .iter()
            .filter(|source| source.state != biomcp_types::SourceState::Skipped)
            .cloned()
            .collect();
        admitted.extend(out.sources.iter().cloned());
        source_snapshot::write(cx, &key, saved, &admitted, deadline)
    });
    match crate::publish::keep(result, out) {
        Ok(Some(token)) => query.with_name_snapshot(token),
        Ok(None) => query.clone(),
        Err(error) => {
            out.local = Some(error);
            query.clone()
        }
    }
}

/// A continuation whose names are gone offers a restart from the first page.
pub(super) fn missing(query: &DrugSearch, out: &mut Outcome) {
    out.body = ReplyData::PoolError { mismatch: false };
    out.next.push(crate::next::Step::run(
        StepKind::Restart,
        &[],
        Request::SearchDrug(query.restart()),
        false,
    ));
}

/// One notice on the searched source names every name searched and why any other was not.
/// `searched` says how the source combined the names, for a search that widened.
pub(super) fn finish<S>(query: &DrugSearch, saved: Saved<S>, searched: &str, out: &mut Outcome) {
    let source = query.source().source();
    let timed_out = saved.unfinished && label_lookup_timed_out(query, &saved, out);
    if let Some(input) = query.query()
        && let Some((index, outcome)) = out
            .sources
            .iter_mut()
            .enumerate()
            .find(|(_, s)| s.source == source)
    {
        let notice = outcome.notices.len();
        outcome.notices.push(SourceNotice::DrugNameSearch {
            input: input.clone(),
            names: SearchName::texts(&saved.names).into(),
            message: if timed_out {
                "Name expansion timed out. Searched only the typed name.".into()
            } else {
                search_names::compact(
                    searched,
                    (saved.names.len() > 1, saved.rejected),
                    &saved.unsettled,
                    &saved.left_out,
                )
                .into()
            },
        });
        if saved.unfinished {
            search_names::unfinished(out, source, index, notice);
        }
    }
    // The searched source's own outcome stands; a lookup that read it stays out of the reply.
    out.sources.extend(
        saved
            .sources
            .into_iter()
            .filter(|lookup| lookup.source != source),
    );
    out.problems.extend(saved.problems);
}

/// Use the typed-only timeout message only when no lookup supplied other names.
fn label_lookup_timed_out<S>(query: &DrugSearch, saved: &Saved<S>, out: &Outcome) -> bool {
    use biomcp_types::{DrugSource, Reason, Status};
    query.source() == DrugSource::OpenfdaLabel
        && out.status() == Status::Complete
        && saved.names.len() <= 1
        && !saved.sources.is_empty()
        && saved
            .sources
            .iter()
            .all(|lookup| lookup.reason == Some(Reason::DeadlineExceeded))
}
