//! Resolve one typed drug name to the names its sources state, for trial and article search.
use super::identity::{Decision, IngredientScope, ProductNames, RecordNames, ResolvedDrug};
use super::name_fit::capped;
pub(crate) use super::name_fit::{
    Corpus, Fit, alternatives, any, one_request_each, pubmed_alternatives, ranked_terms, refused,
    rejected, typed_search,
};
pub(crate) use super::name_gather::{Molecules, gather, salt_base, unfinished, unfinished_lookup};
use super::name_gather::{fallback_molecules, unexpanded};
use crate::{Ctx, Outcome};
use biodata::Text;
use biomcp_fetch::Deadline;
use biomcp_types::{
    DrugSource, Reason, SearchName, SourceNotice, SourceOutcome, SourceState, SourceStatus,
};

/// MyChem rows read per page for one name. The trial-name lookup reads one page of its scoped
/// phrase query; a name get pages free text until a page holds an exact name.
pub(crate) const NAME_ROWS: u32 = 50;
pub(crate) const UNFINISHED: &str = "name lookup unfinished";
/// Fifths of what is left lookups may spend: 8 of the default 20 seconds (1420).
const LOOKUP_FIFTHS: u32 = 2;
/// Why names came from the fallback: get drug's record was not reached in time (1420).
pub(crate) const GUESSED: &str = "name lookup ran out of time";

/// What one lookup settled about a typed name.
#[derive(Debug, Default)]
pub(crate) struct Resolved {
    /// Names to search, most wanted first; one name means the term stays as typed.
    pub names: Vec<SearchName>,
    /// A lookup failed and none gave names, so the search may be missing names.
    pub failed: bool,
    /// Why the term stayed as typed, as a short phrase, when a lookup did not settle it.
    pub unsettled: Option<&'static str>,
    /// Each stated name left out, as `name (reason)`, and counts past a limit.
    pub left_out: Vec<String>,
    /// What the lookup established about the typed name's active-ingredient set.
    pub scope: IngredientScope,
}

/// Run lookups under `drug_name_lookup_seconds`, charging only what they spent.
pub(crate) fn bounded<'a, T>(
    cx: &Ctx<'a>,
    deadline: &mut Deadline<'a>,
    run: impl FnOnce(&mut Deadline<'a>) -> T,
) -> T {
    let share = cx
        .drug_name_lookup
        .min(deadline.remaining() * LOOKUP_FIFTHS / 5);
    let mut lookup = deadline.child(share);
    let started = lookup.remaining();
    let value = run(&mut lookup);
    *deadline = deadline.after_stage(started.saturating_sub(lookup.remaining()));
    value
}

/// Walk the sources until one states the drug's names. A source with several structures, or
/// nothing more to give, passes to the next; a failed source is never read as an empty one.
/// ChEMBL comes before the label because a molecule record carries more names than one product.
/// ChEMBL's records are read from MyChem's copy of ChEMBL, in one request of a fraction of a
/// second, where ChEMBL's own API takes two searches and a molecule read of seconds each, and
/// stalls for whole lookups when it is unwell. They are not read for a name MyChem has no row for.
/// `provider` says which names the searching provider can take, why it cannot take the others,
/// and where its short names were measured.
/// Failed name reads are listed as skipped. The caller decides whether an unfinished lookup
/// leaves its search incomplete.
pub(crate) fn resolve<'a>(
    cx: &Ctx<'a>,
    input: &Text,
    out: &mut Outcome,
    deadline: &mut Deadline<'a>,
    provider: (Fit, Corpus),
    molecules: Molecules,
) -> Resolved {
    let mut ambiguous = None;
    let mut failed = Vec::new();
    let mut unknown = false;
    let mut guessed = None;
    // MyChem holds the record get drug opens. When the caller disabled it or it failed, any
    // names a later source gives are that source's, not the record's, so the search is partial
    // with the reason, never complete (1416).
    let disabled = cx
        .fetch
        .disabled(DrugSource::Mychem.source())
        .then_some(super::identity::DISABLED);
    let mut unread = None;
    for source in [
        DrugSource::Mychem,
        DrugSource::Chembl,
        DrugSource::OpenfdaLabel,
    ] {
        if cx.fetch.disabled(source.source())
            || (source == DrugSource::Chembl
                && (unknown || cx.fetch.disabled(DrugSource::Mychem.source())))
        {
            continue;
        }
        if deadline.remaining().is_zero() {
            failed.push(biomcp_adapters::registry::outcome(
                source.source(),
                SourceStatus::Failed(Some(Reason::DeadlineExceeded)),
            ));
            continue;
        }
        let ResolvedDrug {
            typed: input,
            source,
            evidence: found,
            unfinished,
        } = ResolvedDrug::search(cx, source, input, out, deadline);
        guessed = guessed.or(unfinished);
        match found {
            Decision::Names(found) => {
                return resolved_names(
                    cx,
                    input,
                    out,
                    (source, provider, molecules, guessed.or(disabled).or(unread)),
                    failed,
                    found,
                );
            }
            Decision::Combination(found) => {
                return resolved_combination(cx, input, out, provider, failed, found);
            }
            Decision::MultipleSets(evidence) => {
                return resolved_multiple_sets(input, out, failed, evidence);
            }
            Decision::Ambiguous(evidence) => ambiguous = ambiguous.or(Some(evidence)),
            Decision::Failed(evidence) => {
                unread = unread.or(mychem_down(source, &evidence));
                failed.extend(evidence);
            }
            Decision::Nothing => {}
            Decision::Unknown => unknown = true,
        }
    }
    unexpanded(
        out,
        input,
        (failed, ambiguous),
        guessed.or(disabled),
        unknown,
    )
}

/// Names stated by one resolved drug or label record, ranked and capped for the provider.
fn resolved_names(
    cx: &Ctx<'_>,
    input: &Text,
    out: &mut Outcome,
    (source, provider, molecules, guessed): (
        DrugSource,
        (Fit, Corpus),
        Molecules,
        Option<&'static str>,
    ),
    mut failed: Vec<SourceOutcome>,
    found: RecordNames,
) -> Resolved {
    let RecordNames {
        names,
        preferred,
        official,
        record,
        evidence,
        problems,
        scope,
    } = found;
    let names = fallback_molecules(names, &preferred, guessed, molecules);
    let ranked = (preferred.as_slice(), official.as_slice());
    let kept = capped(names, ranked, input, cx.drug_name_limit, provider);
    let mut message = kept.message(source.source(), &record);
    message.push_str(&super::identity::guess_note(guessed));
    let mut listed = kept.names.clone();
    listed.sort_by_key(lowered);
    record_evidence(out, evidence, input, &listed, message);
    failed.extend(record_read_timed_out(guessed));
    retain_unfinished(out, failed);
    out.problems.extend(problems);
    Resolved {
        left_out: kept.left_out(),
        names: stated(kept.names),
        failed: guessed.is_some(),
        unsettled: guessed,
        scope,
    }
}

/// Names for an established combination product: only names for that exact active-ingredient set.
fn resolved_combination(
    cx: &Ctx<'_>,
    input: &Text,
    out: &mut Outcome,
    provider: (Fit, Corpus),
    failed: Vec<SourceOutcome>,
    found: ProductNames,
) -> Resolved {
    let ProductNames {
        ingredients,
        names,
        evidence,
        problems,
    } = found;
    let kept = capped(names, (&[], &[]), input, cx.drug_name_limit, provider);
    let label = IngredientScope::combination_label(&ingredients);
    let message = format!("Searched names for {label} stated by MyChem.info product rows.");
    let mut listed = kept.names.clone();
    listed.sort_by_key(lowered);
    record_evidence(out, evidence, input, &listed, message);
    retain_unfinished(out, failed);
    out.problems.extend(problems);
    Resolved {
        left_out: kept.left_out(),
        names: stated(kept.names),
        failed: false,
        unsettled: None,
        scope: IngredientScope::Combination(ingredients),
    }
}

/// A product line whose products list different sets of active ingredients stays typed only.
fn resolved_multiple_sets(
    input: &Text,
    out: &mut Outcome,
    failed: Vec<SourceOutcome>,
    evidence: Vec<SourceOutcome>,
) -> Resolved {
    let typed = vec![input.clone()];
    record_evidence(
        out,
        evidence,
        input,
        &typed,
        "Products sold under this name list different sets of active ingredients; \
         searched only the typed term."
            .to_owned(),
    );
    retain_unfinished(out, failed);
    Resolved {
        names: stated(typed),
        failed: false,
        unsettled: Some("multiple products with different active ingredients"),
        left_out: Vec::new(),
        scope: IngredientScope::Unestablished,
    }
}

/// MyChem's row for a record read that ran out of time while the phrase read gave the names: the
/// reply says partial because of that read, so MyChem's row says so too, not `ok` (1436).
fn record_read_timed_out(guessed: Option<&str>) -> Option<SourceOutcome> {
    (guessed == Some(GUESSED)).then(|| {
        biomcp_adapters::registry::outcome(
            DrugSource::Mychem.source(),
            SourceStatus::Failed(Some(Reason::DeadlineExceeded)),
        )
    })
}

/// Why MyChem's record read failed, when MyChem itself failed, as against a reply too long to
/// read whole (1416).
fn mychem_down(source: DrugSource, evidence: &[SourceOutcome]) -> Option<&'static str> {
    let down = evidence.iter().any(|row| {
        row.source == DrugSource::Mychem.source()
            && matches!(row.state, SourceState::Failed | SourceState::Syncing)
    });
    (source == DrugSource::Mychem && down).then_some(super::identity::UNREAD)
}

/// The names the resolver settled on for a typed name: the only place a search's drug names are
/// made, so every name of one drug searches one set (1420).
#[expect(
    clippy::disallowed_methods,
    reason = "The drug resolver states the names a search sends (1420)"
)]
pub(crate) fn stated(names: Vec<Text>) -> Vec<SearchName> {
    names.into_iter().map(SearchName::stated).collect()
}

/// A typed name searched as typed: the resolver left it so, the caller asked for the exact term,
/// or the provider refused the other names (1420).
#[expect(
    clippy::disallowed_methods,
    reason = "A typed name the resolver did not widen is searched as typed (1420)"
)]
pub(crate) fn as_typed(name: &Text) -> SearchName {
    SearchName::stated(name.clone())
}

fn lowered(name: &Text) -> String {
    name.as_str().to_lowercase()
}

pub(super) fn record_evidence(
    out: &mut Outcome,
    mut evidence: Vec<SourceOutcome>,
    input: &Text,
    names: &[Text],
    message: String,
) {
    if let Some(source) = evidence.first_mut() {
        source.notices.push(SourceNotice::DrugNameSearch {
            input: input.clone(),
            names: names.to_vec().into(),
            message: message.into(),
        });
    }
    retain_evidence(out, evidence);
}

fn retain_unfinished(out: &mut Outcome, mut evidence: Vec<SourceOutcome>) {
    evidence.retain_mut(|row| {
        match row.state {
            SourceState::Stale => row.guide("Stale data did not settle the drug-name lookup."),
            SourceState::Failed | SourceState::Syncing => {}
            _ => return false,
        }
        // The fallback supplied names. Keep this read as evidence of a skipped lookup.
        row.set_status(SourceStatus::Skipped(row.reason));
        true
    });
    retain_evidence(out, evidence);
}

/// Keep one row per source. A source that answered one read and left another unfinished, as
/// MyChem does when its record read runs out of time and its copy of ChEMBL still answers, or
/// when a second name's lookup starts with no time left, shows the unfinished read, whichever
/// came first, so a reply never lists one source as both answered and skipped (1436).
fn retain_evidence(out: &mut Outcome, evidence: Vec<SourceOutcome>) {
    for source in evidence {
        let Some(existing) = out.sources.iter_mut().find(|s| s.source == source.source) else {
            out.sources.push(source);
            continue;
        };
        let worse = unsettled(source.state) > unsettled(existing.state);
        if let Some(version) = &source.registry_version {
            existing.registry_version = Some(version.clone());
        }
        for notice in &source.notices {
            if !existing.notices.contains(notice) {
                existing.notices.push(notice.clone());
            }
        }
        if worse {
            existing.set_status(source.status());
        }
    }
}

/// How far a lookup row is from settling its read: an answer, stale data, a source still
/// syncing, a read skipped, then a read that failed.
fn unsettled(state: SourceState) -> u8 {
    match state {
        SourceState::Stale => 1,
        SourceState::Syncing => 2,
        SourceState::Skipped => 3,
        SourceState::Failed => 4,
        _ => 0,
    }
}

/// One compact disclosure for a search that widened its names: how the names were searched, why
/// the term stayed as typed, then each stated name left out with its short reason.
pub(crate) fn compact(
    searched: &str,
    (widened, rejected): (bool, bool),
    unsettled: &[String],
    left_out: &[String],
) -> String {
    let mut parts: Vec<String> = Vec::new();
    if rejected {
        parts.push("provider rejected the other names; typed only".into());
    } else if widened {
        parts.push(searched.into());
    } else if unsettled.is_empty() {
        parts.push("no other names".into());
    }
    if !rejected {
        parts.extend(unsettled.iter().map(|note| {
            if super::identity::guessed(note) {
                format!("{note}; other names from the typed name's own source")
            } else {
                format!("{note}; typed only")
            }
        }));
        parts.extend(left_out.iter().cloned());
    }
    parts.join("; ")
}

/// Keep disabled article providers, exact terms and non-drug free-text queries outside drug-name
/// resolution.
pub(crate) fn article<'a>(
    cx: &Ctx<'a>,
    query: &biomcp_types::ArticleSearch,
    out: &mut Outcome,
    deadline: &mut Deadline<'a>,
) -> Resolved {
    if query.exact_term()
        || crate::article::next::search_sources(query)
            .iter()
            .all(|source| cx.fetch.disabled(*source))
    {
        return Resolved::default();
    }
    query
        .drug_name_input()
        .map_or_else(Resolved::default, |input| {
            bounded(cx, deadline, |lookup| {
                resolve(
                    cx,
                    input,
                    out,
                    lookup,
                    (any, Corpus::Pubmed),
                    Molecules::Added,
                )
            })
        })
}

/// The notice for a provider that searched only the typed term after refusing the names.
pub(crate) fn typed_only(input: &Text, source: biomcp_types::Source) -> SourceNotice {
    SourceNotice::DrugNameSearch {
        input: input.clone(),
        names: vec![input.clone()].into(),
        message: format!("{source} rejected the expanded request; searched the typed term.").into(),
    }
}

/// Stop claiming names no provider searched.
pub(crate) fn retract(out: &mut Outcome) {
    retract_sources(&mut out.sources);
}

/// Stop claiming names no provider searched, in name-lookup evidence kept apart from a reply.
pub(crate) fn retract_sources(sources: &mut [SourceOutcome]) {
    for notice in sources.iter_mut().flat_map(|s| &mut s.notices) {
        if let SourceNotice::DrugNameSearch {
            input,
            names,
            message,
        } = notice
        {
            *names = vec![input.clone()].into();
            *message =
                "The provider rejected the expanded request; searched the typed term.".into();
        }
    }
}
