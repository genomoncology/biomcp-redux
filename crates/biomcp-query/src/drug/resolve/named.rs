//! Resolve complete source names before the unchanged native-ID path.
use super::name_pages;
use crate::drug::aliases::name_evidence::recovery;
use crate::drug::{cber, fork, label_choice, rejected_input, selected_as};
use crate::{Ctx, Outcome, status};
use biodata::{DrugId, Text};
use biomcp_adapters::drugsfda::SALT_OR_ESTER_RANK;
use biomcp_adapters::purple_book::CberProduct;
use biomcp_types::ReplyBody;
use biomcp_types::{
    DrugCard, DrugGet, DrugHeader, DrugNameMatch, DrugNameResolution, DrugSearch, DrugSection,
    DrugSource, Reason, ReplyData, Request, Source, SourceState, Status, Step, StepKind,
    UsageArguments, UsageError,
};
use std::cmp::Reverse;

/// Name match, source tier, a label's original packager before repackagers, more numbered label
/// indications first, then a source key.
pub(in crate::drug) type Rank = (u8, u8, u8, Reverse<u32>, String);
pub(in crate::drug) fn get(cx: &Ctx<'_>, query: &DrugGet) -> Outcome {
    get_with_name_state(cx, query).0
}

/// Also report whether MyChem left the name unresolved or tied.
pub(in crate::drug) fn get_with_name_state(cx: &Ctx<'_>, query: &DrugGet) -> (Outcome, bool) {
    let mut unsettled = false;
    let mut out = resolve_parts(cx, std::slice::from_ref(query), &mut unsettled);
    let out = out
        .pop()
        .unwrap_or_else(|| status::empty(ReplyData::Usage(UsageError::argument("input".into()))));
    (out, unsettled)
}

/// Resolve the name of the first query once and get every query for the chosen record, so
/// label headings of one name share one record read. A name that resolves to no record
/// answers with one outcome for all.
pub(in crate::drug) fn get_parts(cx: &Ctx<'_>, queries: &[DrugGet]) -> Vec<Outcome> {
    resolve_parts(cx, queries, &mut false)
}

fn resolve_parts(cx: &Ctx<'_>, queries: &[DrugGet], unsettled: &mut bool) -> Vec<Outcome> {
    resolve_parts_from(cx, queries, unsettled, true)
}

/// A brand MyChem lists only as products of one ingredient, such as Keytruda, opens that
/// ingredient's drug record, as the generic name does, and keeps each product as a next read
/// (1405). `products` is false for the ingredient's own read, so the redirect happens once.
fn resolve_parts_from(
    cx: &Ctx<'_>,
    queries: &[DrugGet],
    unsettled: &mut bool,
    products: bool,
) -> Vec<Outcome> {
    let mut products_only = false;
    let outs = resolve_named(cx, queries, unsettled, products, &mut products_only);
    // A name that opened no drug record of its own may be a combination product's (1420 review).
    if products
        && queries.first().is_some_and(super::combination::applies)
        && outs
            .first()
            .is_some_and(|out| super::combination::unopened(out, products_only))
        && let Some(parts) = super::combination::parts(cx, queries, unsettled)
    {
        return parts;
    }
    outs
}

fn resolve_named(
    cx: &Ctx<'_>,
    queries: &[DrugGet],
    unsettled: &mut bool,
    products: bool,
    products_only: &mut bool,
) -> Vec<Outcome> {
    let Some(query) = queries.first() else {
        return Vec::new();
    };
    let product = cber::for_query(cx, query);
    let deadline = lookup_deadline(cx);
    let search = match DrugSearch::named(query.input().clone(), query.source(), 50) {
        Ok(search) => search,
        Err(_) => {
            return vec![status::empty(ReplyData::Usage(UsageError::argument(
                "input".into(),
            )))];
        }
    };
    let (mut discovery, mut candidates, mychem) =
        discover(cx, (query, queries), &search, product, unsettled);
    *products_only = mychem
        .as_ref()
        .is_some_and(name_pages::MychemNames::products_only);
    let names = mychem.as_ref().filter(|_| products);
    if let Some(outs) = as_ingredient_parts(cx, queries, names, &candidates, unsettled) {
        return outs;
    }
    if crate::drug::ema::scope_only(&discovery) {
        return vec![crate::drug::ema::scope_get(query, discovery)];
    }
    if unanswered(&discovery, candidates.is_empty()) {
        return queries
            .iter()
            .map(|query| failed_name(&discovery, query))
            .collect();
    }
    let recovered = if query.source() == DrugSource::OpenfdaLabel {
        label_choice::recover(cx, &deadline, queries, &mut candidates, &mut discovery)
    } else {
        None
    };
    let mut seen = std::collections::BTreeSet::new();
    candidates.retain(|(_, header)| seen.insert(header.id.to_string()));
    let Some((_, selected)) = candidates.first() else {
        return vec![match product {
            Some(product) => cber::unresolved(cx, query, product, discovery),
            None => unresolved(query, discovery),
        }];
    };
    let (parts, skipped) = match recovered.map_or_else(
        || {
            let read =
                |id: &DrugId| selected_as(&within(cx, deadline.remaining()), queries, id, true);
            let primary = read(&selected.id)?;
            recover_mychem(query, &candidates, primary, read)
        },
        |parts| Ok((parts, 0)),
    ) {
        Ok(read) => read,
        Err(_) => return vec![rejected_input(query.source(), "input", discovery)],
    };
    let choice = mychem.as_ref().and_then(|names| names.choice(skipped));
    *unsettled |= choice.as_ref().is_some_and(|choice| choice.unsettled);
    let candidates = choice.as_ref().map_or_else(
        || candidates.get(skipped..).unwrap_or(&candidates),
        |choice| choice.distinct.as_slice(),
    );
    parts
        .into_iter()
        .zip(queries)
        .map(|(out, query)| {
            let mut out = settled(
                chosen_name(query, candidates, &discovery, out, choice.as_ref()),
                *unsettled,
            );
            if skipped > 0 {
                disclose_missing_candidates(&mut out, skipped);
            }
            if query.source() == DrugSource::Civic {
                crate::drug::civic::matched_therapies(query, candidates, cx.fresh, &mut out);
            }
            disclose_name_source(cx, query, product, &mut out);
            if query.source() == DrugSource::OpenfdaLabel {
                crate::drug::label_elsewhere::settle(cx, &deadline, query, candidates, &mut out);
            }
            out
        })
        .collect()
}

fn disclose_name_source(
    cx: &Ctx<'_>,
    query: &DrugGet,
    product: Option<CberProduct>,
    out: &mut Outcome,
) {
    if query.source() == DrugSource::OpenfdaLabel
        && let Some(product) = product
    {
        cber::disclose(cx, product, out.status() != Status::Complete, out);
    }
    if query.source() == DrugSource::Chembl
        && out.sources.iter().any(|s| s.state == SourceState::Stale)
    {
        recovery(out, Request::GetDrug(query.clone()));
    }
}

fn discover(
    cx: &Ctx<'_>,
    (query, queries): (&DrugGet, &[DrugGet]),
    search: &DrugSearch,
    product: Option<CberProduct>,
    unsettled: &mut bool,
) -> (
    Outcome,
    Vec<(Rank, DrugHeader)>,
    Option<name_pages::MychemNames>,
) {
    let approvals = queries
        .iter()
        .any(|part| part.sections().contains(&DrugSection::Approvals));
    let (out, mut candidates) = match query.source() {
        DrugSource::Drugsfda => name_pages::fda(cx, query.input(), search, approvals),
        DrugSource::OpenfdaLabel => name_pages::label(cx, query, search, product),
        DrugSource::Mychem => {
            let (out, names) = name_pages::mychem(cx, query, search);
            *unsettled = names.unfinished;
            return (out, names.candidates(), Some(names));
        }
        DrugSource::Chembl => name_pages::chembl(cx, query, search),
        DrugSource::Ema => name_pages::ema(cx, query, search),
        _ => name_pages::discover(cx, search),
    };
    if query.source() == DrugSource::Drugsfda {
        candidates.sort_by(|(a, _), (b, _)| fda_rank_order(a).cmp(&fda_rank_order(b)));
    } else {
        candidates.sort_by(|a, b| a.0.cmp(&b.0));
    }
    (out, candidates, None)
}

/// Salt and ester forms retain the generic tier in the existing FDA application order.
fn fda_rank_order(rank: &Rank) -> (u8, u8, &str) {
    (u8::from(rank.0 != 0), rank.1, &rank.4)
}

/// Whether MyChem answered every attempted native read with a definite miss.
pub(in crate::drug) fn mychem_not_found(parts: &[Outcome]) -> bool {
    !parts.is_empty()
        && parts.iter().all(|part| {
            part.sources.first().is_some_and(|source| {
                source.source == Source::Mychem && source.reason == Some(Reason::NotFound)
            })
        })
}

/// MyChem's search index can name records its exact endpoint no longer serves.
fn recover_mychem(
    query: &DrugGet,
    candidates: &[(Rank, DrugHeader)],
    primary: Vec<Outcome>,
    read: impl Fn(&DrugId) -> Result<Vec<Outcome>, biomcp_types::QueryInvalid>,
) -> Result<(Vec<Outcome>, usize), biomcp_types::QueryInvalid> {
    if query.source() == DrugSource::Mychem && mychem_not_found(&primary) {
        for (index, (_, candidate)) in candidates.iter().enumerate().skip(1) {
            let parts = read(&candidate.id)?;
            if !mychem_not_found(&parts) {
                return Ok((parts, index));
            }
        }
    }
    Ok((primary, 0))
}

fn disclose_missing_candidates(out: &mut Outcome, count: usize) {
    if let Some(source) = out.sources.first_mut() {
        source
            .notices
            .push(biomcp_types::SourceNotice::RequestGuidance {
                data_date: None,
                retry_after_seconds: None,
                message: format!("MyChem.info could not serve {count} higher-ranked name matches.")
                    .into(),
            });
    }
}

fn unresolved(query: &DrugGet, mut discovery: Outcome) -> Outcome {
    discovery.body = ReplyData::Usage(UsageError::Arguments(UsageArguments {
        argument: Some("input".into()),
        next: vec![Step {
            kind: StepKind::Disambiguate,
            args: vec![
                "search".into(),
                "drug".into(),
                query.input().to_string().into(),
                "--source".into(),
                query.source().as_str().into(),
            ]
            .into(),
            options: Default::default(),
        }],
        ..Default::default()
    }));
    discovery
}

/// Read the current applications for a name. An exact brand takes precedence over generic matches.
pub(in crate::drug) fn applications(
    cx: &Ctx<'_>,
    name: &Text,
    query: &DrugSearch,
    brand_only: bool,
) -> (Outcome, Option<Vec<DrugId>>) {
    let (out, candidates) = name_pages::fda(cx, name, query, false);
    let current = !unanswered(&out, true) && out.local.is_none();
    let ids = current.then(|| {
        let best = if brand_only {
            Some(0)
        } else {
            candidates.iter().map(|(rank, _)| rank.0).min()
        };
        let mut seen = std::collections::BTreeSet::new();
        candidates
            .into_iter()
            .filter(|(rank, header)| Some(rank.0) == best && seen.insert(header.id.to_string()))
            .map(|(_, header)| header.id)
            .collect()
    });
    (out, ids)
}

/// A failed discovery keeps the caller's requested section and paging.
fn failed_name(discovery: &Outcome, query: &DrugGet) -> Outcome {
    let mut out = fork(discovery, DrugCard::into_reply(query.clone(), None));
    status::item(&mut out, false, true, false);
    recovery(&mut out, Request::GetDrug(query.clone()));
    out
}

/// Whether the name lookup did not answer. Stale rows answer only with a candidate, whose read
/// says they are stale; with none, the name may be missing only from the stale copy (1081).
fn unanswered(discovery: &Outcome, none: bool) -> bool {
    let unread = |s: &biomcp_types::SourceOutcome| {
        s.state != SourceState::Ok && (none || s.state != SourceState::Stale)
    };
    discovery.dropped || discovery.sources.iter().any(unread)
}

/// A provisional ranking or a record chosen from stale rows is partial.
fn settled(mut out: Outcome, unsettled: bool) -> Outcome {
    let stale = out.sources.iter().any(|s| s.state == SourceState::Stale);
    if (unsettled || stale) && out.status() == Status::Complete {
        status::item(&mut out, true, false, true);
    }
    out
}

fn chosen_name(
    query: &DrugGet,
    candidates: &[(Rank, DrugHeader)],
    discovery: &Outcome,
    mut out: Outcome,
    mychem: Option<&name_pages::Choice>,
) -> Outcome {
    let ranking = if let Some(choice) = mychem {
        choice.ranking
    } else if query.source() == DrugSource::Drugsfda {
        "exact brand before generic; NDA/BLA before ANDA, then earliest approval"
    } else if query.source() == DrugSource::OpenfdaLabel {
        label_choice::RANKING
    } else if query.source() == DrugSource::Ema {
        "exact brand before generic, then earliest marketing authorisation; source search order among equals"
    } else {
        "exact brand before generic; source search order among equals"
    };
    let resolution = DrugNameResolution {
        input: query.input().clone(),
        basis: if candidates.first().is_some_and(|(rank, _)| {
            rank.0 == 0
                || (query.source() == DrugSource::OpenfdaLabel && rank.0 == label_choice::PREFIX)
        }) {
            DrugNameMatch::Brand
        } else {
            DrugNameMatch::Generic
        },
        ranking: ranking.into(),
        total: candidates.len() as u64,
        reason: mychem.map_or_else(
            || match query.source() {
                DrugSource::Drugsfda
                    if candidates
                        .first()
                        .is_some_and(|(rank, _)| rank.0 == SALT_OR_ESTER_RANK) =>
                {
                    Some(
                        "The selected application matched through a salt or ester form \
                         of the requested generic name."
                            .into(),
                    )
                }
                DrugSource::OpenfdaLabel => label_choice::reason(candidates),
                _ => None,
            },
            |choice| choice.reason.clone(),
        ),
        alternatives: candidates
            .iter()
            .skip(1)
            .take(5)
            .map(|(_, h)| Step {
                kind: StepKind::Disambiguate,
                args: vec![
                    "get".into(),
                    "drug".into(),
                    h.id.to_string().into(),
                    "--source".into(),
                    query.source().as_str().into(),
                ]
                .into(),
                options: Default::default(),
            })
            .collect(),
    };
    if annotate(&mut out.body, resolution)
        && mychem.is_some_and(|choice| choice.unsettled && choice.reason.is_some())
    {
        let at = if matches!(out.body, ReplyData::DrugCard { .. }) {
            biodata::text!("/result/header/name_resolution/reason")
        } else {
            biodata::text!("/result/identity/name_resolution/reason")
        };
        status::missing(&mut out, at, Source::Mychem, None);
    }
    carry(discovery, &mut out);
    out
}

/// Keep the lookup's problems and source reads on the record it chose.
pub(in crate::drug) fn carry(discovery: &Outcome, out: &mut Outcome) {
    out.problems.extend(discovery.problems.iter().cloned());
    for source in &discovery.sources {
        if let Some(existing) = out.sources.iter_mut().find(|s| s.source == source.source) {
            status::retain_source_state(existing, source);
            if existing.state == SourceState::Ok && source.source == Source::Mychem {
                existing.count = source.count.or(existing.count);
                existing.retrieved_count = source.retrieved_count.or(existing.retrieved_count);
            }
        } else {
            out.sources.push(source.clone());
        }
    }
}

/// Read the ingredient's record when the name found only products of one ingredient.
fn as_ingredient_parts(
    cx: &Ctx<'_>,
    queries: &[DrugGet],
    mychem: Option<&name_pages::MychemNames>,
    candidates: &[(Rank, DrugHeader)],
    unsettled: &mut bool,
) -> Option<Vec<Outcome>> {
    let query = queries.first()?;
    let ingredient = mychem?.product_ingredient()?;
    // A biologic's FDA name for one maker's product reaches its molecule's record (1420 review).
    if let Some(core) = biologic_core(&ingredient) {
        let mut molecule = false;
        let outs = renamed_parts(cx, queries, core, &mut molecule)?;
        if outs.iter().all(|out| opened_drug(out, core)) {
            *unsettled |= molecule;
            let named = Named::Biologic {
                ingredient: &ingredient,
                core,
            };
            return Some(
                outs.into_iter()
                    .map(|out| as_ingredient(cx, query, named, candidates, out))
                    .collect(),
            );
        }
    }
    if DrugNameMatch::same_identity(&ingredient, query.input().as_str()) {
        return None;
    }
    let outs = renamed_parts(cx, queries, &ingredient, unsettled)?;
    Some(
        outs.into_iter()
            .map(|out| as_ingredient(cx, query, Named::Ingredient(&ingredient), candidates, out))
            .collect(),
    )
}

/// Every part of the query, asked by another name, without a second product redirect.
pub(super) fn renamed_parts(
    cx: &Ctx<'_>,
    queries: &[DrugGet],
    name: &str,
    unsettled: &mut bool,
) -> Option<Vec<Outcome>> {
    let name = Text::new(name).ok()?;
    let renamed = queries
        .iter()
        .map(|q| q.with_name(name.clone()).ok())
        .collect::<Option<Vec<DrugGet>>>()?;
    Some(resolve_parts_from(cx, &renamed, unsettled, false))
}

/// Whether a reply opened a record whose own name is `name`.
fn opened_drug(out: &Outcome, name: &str) -> bool {
    let mut body = out.body.clone();
    header_mut(&mut body)
        .and_then(|header| header.name.as_ref())
        .is_some_and(|own| DrugNameMatch::same_identity(own.as_str(), name))
}

/// The molecule of a biologic's FDA name for one maker's product: the core name before the
/// four-letter suffix, as infliximab for infliximab-dyyb and adalimumab for adalimumab-atto,
/// without the three-letter prefix some carry, as trastuzumab deruxtecan for
/// fam-trastuzumab deruxtecan-nxki. Only a source's ingredient name reaches this, never a
/// brand, so a brand such as Ortho-Cept is not read as one.
fn biologic_core(name: &str) -> Option<&str> {
    let (core, suffix) = name.rsplit_once('-')?;
    let lower = |part: &str| part.chars().all(|c| c.is_ascii_lowercase());
    if suffix.len() != 4 || !lower(suffix) {
        return None;
    }
    let core = match core.split_once('-') {
        Some((prefix, rest)) if prefix.len() == 3 && lower(prefix) => rest,
        _ => core,
    };
    (core.len() >= 5 && !core.contains('-')).then_some(core)
}

/// How the product's ingredient names the record opened in its place.
#[derive(Clone, Copy)]
enum Named<'a> {
    /// The ingredient's own record.
    Ingredient(&'a str),
    /// A biologic's FDA name for one maker's product, and its molecule.
    Biologic { ingredient: &'a str, core: &'a str },
}

/// Name the typed brand on the ingredient's card, say why it opened, and offer each product.
/// A record that is another product, not the ingredient itself, leaves the reply partial.
fn as_ingredient(
    cx: &Ctx<'_>,
    query: &DrugGet,
    named: Named<'_>,
    products: &[(Rank, DrugHeader)],
    mut out: Outcome,
) -> Outcome {
    let typed = query.input().as_str();
    let ids: Vec<String> = products.iter().map(|(_, p)| p.id.to_string()).collect();
    let mut other_product = None;
    if let Some(header) = header_mut(&mut out.body)
        && let Some(resolution) = header.name_resolution.as_mut()
    {
        resolution.input = query.input().clone();
        resolution.basis = DrugNameMatch::Brand;
        let reason = match named {
            Named::Ingredient(ingredient) => {
                let own = header.name.as_ref().map(|name| name.to_string());
                other_product = own.filter(|own| {
                    ![ingredient, typed]
                        .iter()
                        .any(|name| DrugNameMatch::same_identity(own, name))
                });
                match &other_product {
                    None => format!(
                        "MyChem lists {typed} only as products of one ingredient, {ingredient}, \
                         so this is {ingredient}'s drug record, as `get drug {ingredient}` \
                         gives; the product records are {}.",
                        ids.join(", ")
                    ),
                    Some(own) => format!(
                        "MyChem lists {typed} only as products of one ingredient, {ingredient}, \
                         and has no drug record of {ingredient} itself; this record is another \
                         product of it, {own}. The product records are {}.",
                        ids.join(", ")
                    ),
                }
            }
            Named::Biologic { ingredient, core } => format!(
                "MyChem lists {typed} only as products of {ingredient}, the FDA's name for one \
                 maker's {core}: the four-letter suffix names the product, not another \
                 molecule. So this is {core}'s drug record, as `get drug {core}` gives; the \
                 product records are {}.",
                ids.join(", ")
            ),
        };
        resolution.reason = Some(reason.into());
    }
    if other_product.is_some() {
        unsettled_reason(&mut out);
    }
    let mut reads = Vec::new();
    for (_, product) in products.iter().take(5) {
        if let Some(get) = crate::next::checked(
            DrugGet::new(product.id.clone(), DrugSource::Mychem),
            Source::Mychem,
            &mut out.problems,
        ) {
            reads.push(crate::next::Step::run(
                StepKind::Disambiguate,
                &[Source::Mychem],
                Request::GetDrug(get),
                cx.fresh,
            ));
        }
    }
    out.next.extend(reads);
    out
}

/// Say partial, pointing at the name resolution's reason, when the opened record is not the
/// one the name asked for and no other record settles it.
pub(super) fn unsettled_reason(out: &mut Outcome) {
    if out.status() == Status::Complete {
        status::item(out, true, false, true);
    }
    let at = if matches!(out.body, ReplyData::DrugCard { .. }) {
        biodata::text!("/result/header/name_resolution/reason")
    } else {
        biodata::text!("/result/identity/name_resolution/reason")
    };
    status::missing(out, at, Source::Mychem, None);
}

fn annotate(body: &mut ReplyData, resolution: DrugNameResolution) -> bool {
    let Some(header) = header_mut(body) else {
        return false;
    };
    header.name_resolution = Some(resolution);
    true
}

pub(super) fn header_mut(body: &mut ReplyData) -> Option<&mut DrugHeader> {
    Some(match body {
        ReplyData::DrugCard {
            body: Some(body), ..
        } => &mut body.header,
        ReplyData::DrugApprovals {
            body: Some(body), ..
        } => &mut body.identity,
        ReplyData::DrugLabel {
            body: Some(body), ..
        } => &mut body.identity,
        ReplyData::DrugRegulatory {
            body: Some(body), ..
        } => &mut body.identity,
        ReplyData::DrugTargets {
            body: Some(body), ..
        } => &mut body.identity,
        ReplyData::DrugIndications {
            body: Some(body), ..
        } => &mut body.identity,
        ReplyData::DrugCivic {
            body: Some(body), ..
        } => &mut body.identity,
        ReplyData::DrugInteractions {
            body: Some(body), ..
        } => &mut body.identity,
        ReplyData::DrugXrefs {
            body: Some(body), ..
        } => &mut body.identity,
        _ => return None,
    })
}

pub(in crate::drug) fn within<'a>(cx: &Ctx<'a>, budget: std::time::Duration) -> Ctx<'a> {
    Ctx {
        fetch: cx.fetch,
        // Drug source credentials remain in the borrowed Fetch; no drug source contacts NCBI.
        ncbi_email: None,
        budget,
        fresh: cx.fresh,
        drug_name_limit: cx.drug_name_limit,
        drug_name_lookup: cx.drug_name_lookup,
        label_bytes: cx.label_bytes,
        fit_deadline: cx.fit_deadline,
    }
}

/// Track the time spent by nested source commands, which advance their own replay clocks.
#[expect(
    clippy::disallowed_methods,
    reason = "Times nested commands, which charge their own command clocks; it opens no leg (1038)"
)]
pub(in crate::drug) fn lookup_deadline<'a>(cx: &Ctx<'a>) -> biomcp_fetch::Deadline<'a> {
    cx.fetch.deadline(cx.budget)
}
