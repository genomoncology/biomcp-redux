//! Check MyVariant's ClinVar numbers against the archive itself. A missing or wrong
//! number or an unchecked substitution opens one search shared by the page's candidates.
use super::identity::Identity;
use crate::{Ctx, status};
use biodata::{ClinVarVariationId, VariantId};
use biomcp_adapters::clinvar::Comparison;
use biomcp_adapters::{Mapped, Refusal, clinvar};
use biomcp_fetch::{Deadline, RequestError};
use biomcp_types::{
    AssertionSource, Reason, Section, Source, SourceOutcome, VariantAssertionsGet, VariantGet,
    VariantHeader, VariantNamespace, VariantSection,
};
use std::time::Duration;

fn number(row: &VariantHeader) -> Option<ClinVarVariationId> {
    row.identity.ids.iter().find_map(|id| match id {
        VariantId::ClinVarVariation(id) => Some(*id),
        _ => None,
    })
}

fn remove_number(row: &mut VariantHeader) {
    let mut ids = std::mem::take(&mut row.identity.ids).into_vec();
    ids.retain(|id| !matches!(id, VariantId::ClinVarVariation(_) | VariantId::Vcv(_)));
    row.identity.ids = ids.into();
}

struct Lookup<'a> {
    query: &'a VariantGet,
    assertions: Option<&'a VariantAssertionsGet>,
}

impl Lookup<'_> {
    fn display(&self) -> bool {
        self.assertions.map_or_else(
            || super::sections::selected(self.query).any(|s| s == VariantSection::Clinvar),
            |q| q.source() == AssertionSource::Clinvar,
        )
    }

    fn attach(
        &self,
        row: &mut VariantHeader,
        id: ClinVarVariationId,
        archive: clinvar::Assertions,
        candidate: Option<VariantHeader>,
    ) {
        if let Some(candidate) = candidate {
            let mut ids = std::mem::take(&mut row.identity.ids).into_vec();
            ids.push(VariantId::ClinVarVariation(id));
            if (self.assertions.is_some() || !self.query.sections().is_empty())
                && !ids.iter().any(|id| matches!(id, VariantId::Ca(_)))
            {
                let offered = candidate.identity.ids.into_vec();
                ids.extend(
                    offered
                        .into_iter()
                        .filter(|id| matches!(id, VariantId::Ca(_))),
                );
            }
            row.identity.ids = ids.into();
        }
        if !self.display() {
            return;
        }
        let page = VariantAssertionsGet::from_identity(
            VariantId::ClinVarVariation(id),
            self.query.assertion_limit(AssertionSource::Clinvar),
            self.query.section_offset(),
            self.query.clinvar_kind(),
        );
        let page = match (page, self.assertions) {
            (Ok(page), Some(query)) => query.with_input(page.input().clone()),
            (Ok(page), None) => page,
            (Err(_), _) => return unavailable(row, Reason::NoJoinId),
        };
        row.sections.get_or_insert_default().clinvar =
            Some(super::assertions::archive_section(&page, archive));
    }
}

/// A coordinate can carry the same rs number as the candidate that offered it.
fn identifiers(
    query: &VariantGet,
    rows: &[VariantHeader],
) -> (Option<VariantId>, Vec<ClinVarVariationId>) {
    let ids = rows
        .first()
        .into_iter()
        .flat_map(|row| row.identity.ids.iter());
    let rs = query
        .input()
        .identity()
        .into_iter()
        .chain(ids)
        .find(|id| matches!(id, VariantId::Rs(_)))
        .cloned();
    let mut known = Vec::new();
    for id in rows.iter().filter_map(number) {
        if !known.contains(&id) {
            known.push(id);
        }
    }
    (rs, known)
}

pub(super) fn applies(cx: &Ctx<'_>, query: &VariantGet, found: &Identity) -> bool {
    found.error.is_none()
        && !cx.fetch.disabled(Source::ClinVar)
        && matches!(
            query.input().namespace(),
            VariantNamespace::Rs | VariantNamespace::Chromosome
        )
        && found.rows.iter().all(|row| row.source == Source::MyVariant)
}

/// The check and the work that already has its own identifiers share a start time.
pub(super) fn alongside(
    cx: &Ctx<'_>,
    query: &VariantGet,
    assertions: Option<&VariantAssertionsGet>,
    deadline: Deadline<'_>,
    found: &mut Identity,
    work: impl FnOnce() + Send,
) {
    crate::fan_out::run(vec![
        Box::new(|| {
            join(cx, query, assertions, deadline, found);
        }),
        Box::new(work),
    ]);
}

/// A failed comparison must not turn into a list of choices or a conversion hint.
pub(super) fn join(
    cx: &Ctx<'_>,
    query: &VariantGet,
    assertions: Option<&VariantAssertionsGet>,
    deadline: Deadline<'_>,
    found: &mut Identity,
) -> Option<Reason> {
    if !applies(cx, query, found) {
        return None;
    }
    let lookup = Lookup { query, assertions };
    let optional = !lookup.display() && !found.rows.is_empty();
    let mut stage = deadline.after_stage(found.elapsed);
    if optional {
        stage = stage.child(Duration::from_secs(3));
    }
    let previous = (found.local, found.dropped);
    let elapsed = std::mem::take(&mut found.elapsed);
    let result = check(cx, &lookup, stage, found);
    found.elapsed += elapsed;
    let reason = result.err()?;
    if optional {
        (found.local, found.dropped) = previous;
    }
    if let Some(source) = found.sources.last_mut() {
        if optional {
            source.set_status(biomcp_types::SourceStatus::Skipped(Some(reason)));
        }
        source.guide("BioMCP could not check every MyVariant number against ClinVar's description of the change.");
    }
    if lookup.display() {
        for row in &mut found.rows {
            if row.sections.as_ref().is_none_or(|s| s.clinvar.is_none()) {
                unavailable(row, reason);
            }
        }
    }
    Some(reason)
}

/// Stop at the first failed read, even if more candidates need checking.
fn check(
    cx: &Ctx<'_>,
    lookup: &Lookup<'_>,
    deadline: Deadline<'_>,
    found: &mut Identity,
) -> Result<(), Reason> {
    let (rs, known) = identifiers(lookup.query, &found.rows);
    let mut pending = Pending::default();
    for &id in &known {
        let read = archive(cx, deadline.after_stage(found.elapsed), id);
        found.elapsed += read.elapsed;
        associate(lookup, found, id, read, None, &mut pending)?;
        refreshed(found)?;
    }
    let Some(rs) = rs else { return Ok(()) };
    // Confirmed rs candidates need no further search. A typed change can
    // still need a separate call for the reference allele.
    if !found.rows.is_empty()
        && pending.resolved(found)
        && (pending.paired.is_empty() || lookup.query.input().namespace() == VariantNamespace::Rs)
    {
        return Ok(());
    }
    let read = find(cx, deadline.after_stage(found.elapsed), &rs, &known);
    found.elapsed += read.elapsed;
    let (mut rows, unchanged) = candidates(found, read, &rs)?;
    refreshed(found)?;
    if found.rows.is_empty() && !rows.is_empty() {
        found.rows = rows;
        found.resolver = Some(Source::ClinVar);
        return set_aside(cx, lookup, deadline, found, &unchanged);
    }
    // A record of the unchanged bases is read while a candidate still lacks its record,
    // so that the reply names it.
    rows.sort_by_key(|row| !number(row).is_some_and(|id| unchanged.contains(&id)));
    for candidate in rows {
        let Some(id) = number(&candidate) else {
            continue;
        };
        if known.contains(&id) || (pending.paired.is_empty() && pending.resolved(found)) {
            continue;
        }
        let read = archive(cx, deadline.after_stage(found.elapsed), id);
        found.elapsed += read.elapsed;
        associate(lookup, found, id, read, Some(candidate), &mut pending)?;
        refreshed(found)?;
    }
    Ok(())
}

/// ClinVar's own records are the candidates here. One of the unchanged bases on the asked
/// build is named beside them.
fn set_aside(
    cx: &Ctx<'_>,
    lookup: &Lookup<'_>,
    deadline: Deadline<'_>,
    found: &mut Identity,
    unchanged: &[ClinVarVariationId],
) -> Result<(), Reason> {
    for &id in unchanged {
        let read = archive(cx, deadline.after_stage(found.elapsed), id);
        found.elapsed += read.elapsed;
        let archive = read.keep(found)?.value;
        refreshed(found)?;
        if name_unchanged(lookup, found, id, &archive) {
            found.rows.retain(|row| number(row) != Some(id));
        }
    }
    if found.rows.is_empty() {
        found.resolver = None;
    }
    Ok(())
}

/// Say which base a record describes and offer it, when ClinVar gives it two equal bases on
/// the asked build. It is then attached to no candidate.
fn name_unchanged(
    lookup: &Lookup<'_>,
    found: &mut Identity,
    id: ClinVarVariationId,
    archive: &clinvar::Assertions,
) -> bool {
    let build = lookup.query.myvariant_build();
    let Some((place, base)) = archive.unchanged(build) else {
        return false;
    };
    let requested = found.rows.first().filter(|_| typed(lookup, found));
    let message = match requested {
        Some(row) => format!(
            "ClinVar record {} describes {base}, which {build} itself carries. It does not describe the requested change {}.",
            id.get(),
            row.record.entry.id
        ),
        None => format!(
            "ClinVar record {} describes {base}, the base {build} itself carries at {place}. It is not one of these alleles.",
            id.get()
        ),
    };
    if let Some(source) = found.sources.last_mut() {
        source.guide(message);
    }
    found
        .references
        .extend(record_call(id, &mut found.problems));
    true
}

fn typed(lookup: &Lookup<'_>, found: &Identity) -> bool {
    !found.by_name && lookup.query.input().namespace() == VariantNamespace::Chromosome
}

/// A record for one side of a reversed pair does not rule out a record for the other.
#[derive(Default)]
struct Pending {
    unchecked: Vec<biodata::Text>,
    paired: Vec<biodata::Text>,
}

impl Pending {
    fn unverified(&mut self, key: &biodata::Text) {
        if matches!(
            super::scope::nucleotide_edit(key.as_str()),
            Some((biodata::hgvs::NaEdit::Substitution { .. }, _))
        ) {
            self.unchecked.push(key.clone());
        }
    }

    fn resolved(&self, found: &Identity) -> bool {
        self.unchecked.is_empty() && found.rows.iter().all(|row| number(row).is_some())
    }
}

fn record_call(
    id: ClinVarVariationId,
    problems: &mut Vec<biomcp_types::Problem>,
) -> Option<crate::next::Step> {
    let input = crate::next::checked(
        biomcp_types::VariantInput::from_identity(VariantId::ClinVarVariation(id)),
        Source::ClinVar,
        problems,
    )?;
    let query = crate::next::checked(
        VariantAssertionsGet::new(input, AssertionSource::Clinvar),
        Source::ClinVar,
        problems,
    )?;
    Some(crate::next::Step::run(
        biomcp_types::StepKind::Pivot,
        &[Source::ClinVar],
        biomcp_types::Request::VariantAssertions(query),
        false,
    ))
}

/// An expired copy can still answer, but the refresh failed. Stop here too.
fn refreshed(found: &Identity) -> Result<(), Reason> {
    if let Some(source) = found.sources.last()
        && source.state == biomcp_types::SourceState::Stale
    {
        return Err(source.reason.unwrap_or(Reason::Unavailable));
    }
    Ok(())
}

/// Keep an unchecked number until an archive confirms the substitution.
fn associate(
    lookup: &Lookup<'_>,
    found: &mut Identity,
    id: ClinVarVariationId,
    read: Archive,
    candidate: Option<VariantHeader>,
    pending: &mut Pending,
) -> Result<(), Reason> {
    let supplied = candidate.is_none();
    let mut matched = None;
    let mapped = read.keep(found)?;
    let mut unverified = false;
    let build = lookup.query.myvariant_build();
    let unchanged = name_unchanged(lookup, found, id, &mapped.value);
    if unchanged {
        pending.paired.clear();
    }
    for row in &mut found.rows {
        let eligible = if supplied {
            number(row) == Some(id)
        } else {
            number(row).is_none() || pending.unchecked.contains(&row.record.entry.id)
        };
        let key = &row.record.entry.id;
        if !eligible && (supplied || !pending.paired.contains(key)) {
            continue;
        }
        let comparison = if unchanged {
            Comparison::Other
        } else {
            mapped.value.compare(row, build)
        };
        if !eligible {
            // The candidate already has its record.
            if comparison == Comparison::Paired {
                if let Some(source) = found.sources.last_mut() {
                    source.guide(format!(
                        "ClinVar record {} describes the change {key} on {build}.",
                        id.get()
                    ));
                }
                found
                    .references
                    .extend(record_call(id, &mut found.problems));
                pending.paired.retain(|paired| paired != key);
            }
            continue;
        }
        match comparison {
            Comparison::Other if supplied => {
                found.rejected.push(row.record.entry.id.clone());
                remove_number(row);
            }
            Comparison::Unknown if supplied => {
                unverified = true;
                pending.unverified(key);
                matched = Some(row);
            }
            comparison @ (Comparison::Same | Comparison::Paired) => {
                if comparison == Comparison::Paired {
                    pending.paired.push(key.clone());
                }
                if !supplied && number(row).is_some() {
                    pending.unchecked.retain(|key| key != &row.record.entry.id);
                    remove_number(row);
                }
                matched = Some(row);
                if !supplied {
                    break;
                }
            }
            Comparison::Unknown | Comparison::Other => {}
        }
    }
    if unverified && let Some(source) = found.sources.last_mut() {
        source.guide(format!(
            "BioMCP could not check the MyVariant number clinvar:{} against ClinVar's description of the change.",
            id.get()
        ));
    }
    found.dropped |= mapped.refusals == Refusal::Refused;
    status::append(&mut found.problems, mapped.problems);
    let Some(row) = matched else { return Ok(()) };
    lookup.attach(row, id, mapped.value, candidate);
    Ok(())
}

/// The single alleles ClinVar files under the number, and which of them are unchanged on
/// its canonical assembly.
fn candidates(
    found: &mut Identity,
    mut read: Read<clinvar::Stated>,
    rs: &VariantId,
) -> Result<(Vec<VariantHeader>, Vec<ClinVarVariationId>), Reason> {
    if found.rows.is_empty()
        && let Err(error) = read.result.as_ref()
    {
        found.error = Some(*error);
        found.reason = status::reason(*error);
    }
    let stated = match &read.result {
        Ok(stated) => stated,
        Err(_) => return read.keep(found).map(|s| (s.alleles.value, s.unchanged)),
    };
    let source = &mut read.source;
    if stated.unread {
        source.guide(format!(
            "ClinVar's search finds more records for {rs} than were read, so one may be missing here."
        ));
    }
    if !stated.others.is_empty() {
        let others: Vec<_> = stated.others.iter().map(ToString::to_string).collect();
        source.guide(format!(
            "ClinVar also names {rs} in records of several changes together or of the \
             unchanged bases. They are not one of these alleles: {}.",
            others.join(", ")
        ));
    }
    let stated = read.keep(found)?;
    found.dropped |= stated.alleles.refusals == Refusal::Refused;
    status::append(&mut found.problems, stated.alleles.problems);
    Ok((stated.alleles.value, stated.unchanged))
}

fn unavailable(row: &mut VariantHeader, reason: Reason) {
    row.sections.get_or_insert_default().clinvar =
        Some(Section::unavailable(Source::ClinVar, reason));
}

struct Read<T> {
    elapsed: Duration,
    source: SourceOutcome,
    result: Result<T, RequestError>,
}

impl<T> Read<T> {
    fn keep(self, found: &mut Identity) -> Result<T, Reason> {
        found.sources.push(self.source);
        self.result.map_err(|error| {
            found.local = found.local.or(status::local(error));
            status::reason(error).unwrap_or(Reason::Unavailable)
        })
    }
}

type Archive = Read<Mapped<clinvar::Assertions>>;

fn archive(cx: &Ctx<'_>, deadline: Deadline<'_>, id: ClinVarVariationId) -> Archive {
    read(cx, deadline, |leg| {
        clinvar::assertions(leg, &id.get().to_string(), None, None)
    })
}

fn find(
    cx: &Ctx<'_>,
    deadline: Deadline<'_>,
    rs: &VariantId,
    known: &[ClinVarVariationId],
) -> Read<clinvar::Stated> {
    read(cx, deadline, |leg| clinvar::stated(leg, rs, known))
}

fn read<T>(
    cx: &Ctx<'_>,
    deadline: Deadline<'_>,
    fetch: impl FnOnce(&biomcp_fetch::Leg<'_>) -> Result<T, RequestError>,
) -> Read<T> {
    let leg = cx
        .fetch
        .leg(&clinvar::SPEC, deadline)
        .fresh(cx.fresh)
        .single_attempt();
    let started = leg.remaining();
    let result = fetch(&leg);
    Read {
        elapsed: started.saturating_sub(leg.remaining()),
        source: status::source(
            Source::ClinVar,
            leg.finish(),
            result.as_ref().err().copied(),
        ),
        result,
    }
}
