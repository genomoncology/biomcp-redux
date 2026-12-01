//! Native ancestry pagination reuses the same identity and gnomAD requests.
use crate::{Ctx, Outcome, status};
use biodata::PopulationDataType;
use biomcp_adapters::gnomad;
use biomcp_fetch::RequestError;
use biomcp_types::Paged;
use biomcp_types::ReplyBody;
use biomcp_types::{
    GnomadCounts, PageInfo, Reason, Request, Section, Source, SourceStatus, StepKind,
    VariantPopulationQuery, VariantPopulationResult,
};

pub(crate) fn get(cx: &Ctx<'_>, query: &VariantPopulationQuery) -> Outcome {
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    let mut read = read(cx, query, deadline);
    let total = read.groups.len() as u64;
    let groups: Box<[_]> = read
        .groups
        .into_iter()
        .skip(query.offset() as usize)
        .take(query.limit() as usize)
        .collect();
    let returned = groups.len() as u32;
    let page = query.detail().then_some(PageInfo {
        offset: query.offset(),
        returned,
        total,
        pool: None,
        truncated: None,
    });
    let mut next = Vec::new();
    if query.offset() as u64 + u64::from(returned) < total {
        next.push(crate::next::Step::run(
            StepKind::Page,
            &[biomcp_types::Source::Gnomad],
            Request::VariantPopulation(query.at_offset(query.offset() + returned)),
            false,
        ));
    }
    next.extend(choices(
        query,
        &read.candidates,
        read.myvariant_build,
        &mut read.problems,
    ));
    let status = match &read.population {
        Section::Data { .. } => status::item_status(true, false, read.dropped),
        _ if read.candidates.len() > 1 => status::item_status(true, false, read.dropped),
        Section::Empty { .. } => status::item_status(read.dropped, false, read.dropped),
        Section::Unavailable {
            reason: Reason::OutOfScope,
            ..
        } => status::item_status(true, false, true),
        _ if read.population_refused => status::item_status(true, false, true),
        _ => status::item_status(false, true, false),
    };
    let out = crate::status::finish(
        [status],
        crate::status::Parts {
            dropped: read.dropped,
            body: (VariantPopulationResult {
                population: read.population,
                groups,
                candidates: std::mem::take(&mut read.candidates).into(),
            })
            .with_query(
                query.answered_query(
                    read.sources
                        .iter()
                        .find(|s| Some(s.source) == read.resolver)
                        .or_else(|| read.sources.first()),
                    super::population_scope::dataset(&read.sources),
                ),
            ),
            page,
            sources: read.sources,
            problems: read.problems,
            next,
            local: read.local,
        },
    );
    command.finish(deadline.remaining());
    out
}
struct PopulationRead {
    dropped: bool,
    resolver: Option<Source>,
    myvariant_build: Option<biodata::Build>,
    population_refused: bool,
    population: Section<biomcp_types::VariantPopulation>,
    groups: Vec<GnomadCounts>,
    candidates: Vec<biomcp_types::VariantHeader>,
    sources: Vec<biomcp_types::SourceOutcome>,
    problems: Vec<biomcp_types::Problem>,
    local: Option<RequestError>,
}
fn read(
    cx: &Ctx<'_>,
    query: &VariantPopulationQuery,
    mut deadline: biomcp_fetch::Deadline<'_>,
) -> PopulationRead {
    let mut read = PopulationRead {
        dropped: false,
        resolver: None,
        myvariant_build: None,
        population_refused: false,
        population: Section::unavailable(Source::Gnomad, Reason::NoJoinId),
        groups: Vec::new(),
        candidates: Vec::new(),
        sources: Vec::new(),
        problems: Vec::new(),
        local: None,
    };
    if cx.fetch.disabled(Source::Gnomad) {
        return read.disabled();
    }
    let identity = match query.identity() {
        Ok(identity) => identity,
        Err(_) => return read.unavailable(Reason::Rejected),
    };
    if super::population_scope::input_outside(identity.input()) {
        return read.outside_scope();
    }
    if !super::population_identity::use_native_coordinate(cx.fetch, &identity) {
        let found = super::population_identity::resolve(cx, &identity, deadline);
        deadline = deadline.after_stage(found.elapsed);
        read.resolver = found.resolver;
        read.myvariant_build = found.myvariant_build;
        read.dropped = found.dropped;
        read.sources = found.sources;
        read.problems = found.problems;
        read.local = found.local;
        read.candidates = found.rows;
        if let Some(reason) = found.reason {
            return read.unavailable(reason);
        }
    }
    if super::population_scope::candidate_outside(&read.candidates) {
        return read.outside_scope();
    }
    let joined = super::population_identity::read(cx, &identity, &read.candidates, deadline);
    deadline = deadline.after_stage(joined.elapsed);
    read.sources.extend(joined.sources);
    read.problems.extend(joined.problems);
    read.local = read.local.or(joined.local);
    if let Some(reason) = joined.reason {
        return read.unavailable(reason);
    }
    let Some(id) = joined.id else {
        if read.candidates.len() < 2 {
            read.problems.push(biomcp_types::Problem {
                source: Source::Gnomad,
                record: None,
                field: "GRCh38_allele".into(),
                code: biomcp_types::ProblemCode::ValueUnknown,
            });
        }
        read.problems.push(super::identity::missing(Source::Gnomad));
        return read;
    };
    let (section, groups, source, error, dropped) = load(
        cx,
        query,
        &id,
        joined.unnormalized,
        &read.candidates,
        &mut read.problems,
        deadline,
    );
    read.dropped |= dropped;
    read.population_refused = dropped;
    read.problems.extend(projection_problems(&section, &groups));
    read.sources.push(source);
    read.population = section;
    read.groups = groups;
    read.local = read.local.or(error);
    read.candidates.clear();
    read
}

impl PopulationRead {
    fn disabled(mut self) -> Self {
        self.sources.push(biomcp_adapters::registry::outcome(
            Source::Gnomad,
            SourceStatus::Skipped(Some(Reason::Disabled)),
        ));
        self.unavailable(Reason::Disabled)
    }

    fn unavailable(mut self, reason: Reason) -> Self {
        self.population = Section::unavailable(Source::Gnomad, reason);
        self
    }

    fn outside_scope(mut self) -> Self {
        self.sources.push(super::population_scope::skipped());
        self.candidates.clear();
        self.unavailable(Reason::OutOfScope)
    }
}
fn choices(
    query: &VariantPopulationQuery,
    candidates: &[biomcp_types::VariantHeader],
    myvariant_build: Option<biodata::Build>,
    problems: &mut Vec<biomcp_types::Problem>,
) -> Vec<crate::next::Step> {
    candidates
        .iter()
        .filter(|_| candidates.len() > 1)
        .filter_map(|row| {
            let (request, source) = super::identity::choice(row, myvariant_build, problems)?;
            let (request, sources) = match request {
                Request::GetVariant(identity) if candidates.len() > 1 => {
                    let query = crate::next::checked(
                        query.with_identity(identity.input().clone(), identity.build()),
                        row.source,
                        problems,
                    )?;
                    (
                        Request::VariantPopulation(query),
                        vec![source, biomcp_types::Source::Gnomad],
                    )
                }
                request => (request, vec![source]),
            };
            Some(crate::next::Step::run(
                StepKind::Disambiguate,
                &sources,
                request,
                false,
            ))
        })
        .collect()
}
fn load(
    cx: &Ctx<'_>,
    query: &VariantPopulationQuery,
    id: &str,
    unnormalized: bool,
    candidates: &[biomcp_types::VariantHeader],
    problems: &mut Vec<biomcp_types::Problem>,
    deadline: biomcp_fetch::Deadline<'_>,
) -> (
    Section<biomcp_types::VariantPopulation>,
    Vec<GnomadCounts>,
    biomcp_types::SourceOutcome,
    Option<RequestError>,
    bool,
) {
    let leg = cx.fetch.leg(&gnomad::SPEC, deadline).fresh(cx.fresh);
    let mut groups = Vec::new();
    let mut dropped = false;
    let result = gnomad::variant::population(&leg, id).and_then(|raw| {
        dropped |= raw.refusals == biomcp_adapters::Refusal::Refused;
        problems.extend(raw.problems);
        raw.value
            .map(|raw| {
                let summary = super::population::summary(&raw, candidates, problems)?;
                if query.detail() {
                    groups = ancestry(&raw);
                }
                Ok(summary)
            })
            .transpose()
    });
    let error = result.as_ref().err().copied();
    let mut source = status::source(Source::Gnomad, leg.finish(), error);
    let section = super::population::source_section(result, id, dropped, unnormalized, &mut source);
    (
        section,
        groups,
        source,
        error.and_then(status::local),
        dropped,
    )
}

fn ancestry(raw: &gnomad::variant::Variant) -> Vec<GnomadCounts> {
    let mut groups = Vec::new();
    for (data_type, data) in [
        (PopulationDataType::Exomes, &raw.exome),
        (PopulationDataType::Genomes, &raw.genome),
    ] {
        if let Some(data) = data {
            for group in &data.populations {
                groups.push(super::population::counts(data, data_type, Some(group)));
            }
        }
    }
    groups
}

fn projection_problems(
    section: &Section<biomcp_types::VariantPopulation>,
    groups: &[GnomadCounts],
) -> Vec<biomcp_types::Problem> {
    let mut problems = Vec::new();
    if let Section::Data { .. } = &section {
        for group in groups {
            if group.group_id.is_some() && group.ancestry_group.is_none() && group.sex.is_none() {
                problems.push(biomcp_types::Problem {
                    source: Source::Gnomad,
                    record: group.group_id.clone(),
                    field: "population_group".into(),
                    code: biomcp_types::ProblemCode::ValueUnknown,
                });
            }
        }
    }
    problems
}
