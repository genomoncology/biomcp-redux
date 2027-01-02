use crate::{Action, Bundle, Ctx, Outcome, gene, status};
use biodata::PurpleBookLicensedProduct;
use biomcp_adapters::{fda_cdx, hgnc, ncit, purple_book};
use biomcp_fetch::{KeyKind, Leg, RequestError};
use biomcp_types::Paged;
use biomcp_types::ReplyBody;
use biomcp_types::{
    DiagnosticCompanion, DiagnosticSearch, DrugGet, DrugSource, GeneInput, GeneResolution,
    PageInfo, Request, Source, SourceOutcome, SourceState, Status, StepKind,
};
use std::collections::HashSet;

pub(super) fn search(cx: &Ctx<'_>, q: &DiagnosticSearch) -> Outcome {
    let mut out = super::empty(
        (DiagnosticCompanion {
            items: Box::default(),
            count_unit: None,
            distinct_id_total: None,
            snapshot: None,
        })
        .with_query(q.clone()),
    );
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    let named = q.name().map(|name| licences(cx, name, deadline));
    let products = named
        .as_ref()
        .map_or(&[][..], |(found, _)| found.as_slice());
    let leg = cx.fetch.leg(&fda_cdx::SPEC, deadline).fresh(cx.fresh);
    let mut looked_up = (None, Vec::new());
    let mut drug_notices = Vec::new();
    let marker = |asked: &biodata::Text, cells: &[&str]| {
        let mut marker = Marker {
            cx,
            deadline,
            asked,
            cells,
            hgnc: cx.fetch.leg(&hgnc::SPEC, deadline).fresh(cx.fresh),
            ncit: None,
            printed: Vec::new(),
        };
        looked_up = marker.look_up(&mut out);
        marker.printed
    };
    let error = match fda_cdx::search(&leg, q, products, marker) {
        Ok(page) => {
            record_copy_notice(&leg, &page);
            drug_notices = page.drug_notices;
            let pinned = page
                .info
                .content_revision
                .as_deref()
                .and_then(|v| v.parse().ok())
                .map_or_else(|| q.clone(), |v| q.with_bundle_revision(v));
            pivots(&mut out, &page.items, cx.fresh);
            let returned = page.items.len() as u32;
            next_page(&mut out, &pinned, returned, page.total, cx.fresh);
            crate::status::item(&mut out, true, false, false);
            out.problems.extend(page.problems);
            out.page = Some(PageInfo {
                offset: q.offset(),
                returned,
                total: page.total,
                pool: None,
                truncated: None,
            });
            out.body = (DiagnosticCompanion {
                items: page.items,
                count_unit: None,
                distinct_id_total: None,
                snapshot: page.info.content_revision.clone(),
            })
            .with_query(q.clone());
            None
        }
        Err(error) => Some(error),
    };
    out.local = error.and_then(status::local);
    let mut source = status::source(Source::FdaCdx, leg.finish(), error);
    if error.is_none() && q.biomarker().is_some() {
        source.guide(fda_cdx::BIOMARKER_SCOPE);
        if let Some(note) = looked_up.0 {
            source.guide(note);
        }
    }
    let joined = !drug_notices.is_empty();
    for notice in drug_notices {
        source.guide(notice);
    }
    if matches!(source.state, SourceState::Stale) && out.status() == Status::Complete {
        crate::status::item(&mut out, true, false, true);
    }
    suggest_sync(&mut out, &source);
    let cdx = out.sources.len();
    out.sources.push(source);
    if let Some((_, licences)) = named.filter(|(_, row)| joined || row.state != SourceState::Ok) {
        cite(&mut out, cdx, licences);
    }
    out.sources.extend(looked_up.1);
    status::search(&mut out);
    command.finish(deadline.remaining());
    out
}

fn next_page(out: &mut Outcome, q: &DiagnosticSearch, returned: u32, total: u64, fresh: bool) {
    if u64::from(q.offset()) + u64::from(returned) < total {
        super::next::push(
            out,
            StepKind::Page,
            &[q.source().source()],
            Request::SearchDiagnostic(q.at_offset(q.offset() + returned)),
            fresh,
        );
    }
}

/// Add the Purple Book to the sources, when it joined a row or couldn't be read. Without it a row
/// that prints the drug another way isn't found, so the total is unfinished whatever it is.
fn cite(out: &mut Outcome, cdx: usize, licences: biomcp_types::SourceOutcome) {
    if licences.state != SourceState::Ok && out.page.is_some() {
        status::unread(out, biodata::text!("/page/total"), licences.source);
        if let Some(source) = out.sources.get_mut(cdx) {
            source.guide("The Purple Book was not read, so any row that prints this drug another way is missing from the results and the total.");
        }
    }
    out.sources.push(licences);
}

/// The licences the Purple Book lists under a drug's name, which FDA's list prints beside its own
/// spelling of the drug, and the Purple Book as a source of the reply.
fn licences(
    cx: &Ctx<'_>,
    name: &biodata::Text,
    deadline: biomcp_fetch::Deadline<'_>,
) -> (Vec<PurpleBookLicensedProduct>, biomcp_types::SourceOutcome) {
    let leg = cx.fetch.leg(&purple_book::SPEC, deadline);
    match purple_book::licences_named(&leg, name.as_str()) {
        Ok((found, copy)) => {
            drop(leg.finish());
            (found, purple_book::cited(&copy))
        }
        Err(error) => (
            Vec::new(),
            status::source(Source::PurpleBook, leg.finish(), Some(error)),
        ),
    }
}

fn suggest_sync(out: &mut Outcome, source: &biomcp_types::SourceOutcome) {
    if crate::next::wants_sync(source) {
        out.next.push(crate::next::Step::new(
            StepKind::Sync,
            &[biomcp_types::Source::FdaCdx],
            Action::Sync {
                bundle: Bundle::FDA_CDX,
            },
        ));
    }
}

fn record_copy_notice(leg: &biomcp_fetch::Leg<'_>, page: &fda_cdx::Search) {
    let newest = page.newest_date.map(|date| date.to_string());
    let empty = page.total == 0;
    leg.bundle_notice(biomcp_fetch::BundleNotice {
        copy: biomcp_fetch::BundleCopy::Retrieved {
            retrieved_at: page.info.retrieved_at,
            newest_date: match newest.as_deref() {
                Some(date) => biomcp_fetch::CopyRowDate::Dated(date),
                None => biomcp_fetch::CopyRowDate::Undated,
            },
            stale: !page.info.fresh,
        },
        unrefreshed: page.unrefreshed,
        empty,
        empty_note: Some("A newer approval may be missing."),
        note: None,
        update: (empty || page.unrefreshed.is_some())
            .then_some(biomcp_fetch::BundleUpdate::Sync("fda-cdx")),
    });
}
/// The asked marker's other names, as the biomarker cells of FDA's table print them.
struct Marker<'m, 'c> {
    cx: &'m Ctx<'c>,
    deadline: biomcp_fetch::Deadline<'c>,
    asked: &'m biodata::Text,
    cells: &'m [&'m str],
    hgnc: Leg<'c>,
    /// Opened when NCI is first asked: HGNC's set is a long download on a first call.
    ncit: Option<Leg<'c>>,
    printed: Vec<Box<str>>,
}

type Read<T> = Result<T, (Source, RequestError)>;

fn at<T>(source: Source, read: Result<T, RequestError>) -> Read<T> {
    read.map_err(|error| (source, error))
}

impl Marker<'_, '_> {
    /// Collect the names, and say which were searched. The total is unfinished when a source
    /// wasn't read, and when no cell prints the marker: FDA's cells are free text, so that proves
    /// no absence (1755).
    fn look_up(&mut self, out: &mut Outcome) -> (Option<String>, Vec<SourceOutcome>) {
        let failed = self.names(out).err();
        let asked = self.asked.as_str().trim();
        let others = self.printed.join(" or ");
        let note = if !others.is_empty() {
            Some(format!(
                "Searched for \"{asked}\" also as {others} in the FDA biomarker column."
            ))
        } else if self.cells.iter().any(|cell| fda_cdx::names(cell, asked)) {
            None
        } else {
            status::unread(out, biodata::text!("/page/total"), Source::FdaCdx);
            let mut seen = HashSet::new();
            let cells = self.cells.iter();
            let cells = cells.map(|cell| cell.split_whitespace().collect::<Vec<_>>().join(" "));
            let cells = cells.filter(|cell| !cell.is_empty() && seen.insert(cell.to_lowercase()));
            Some(format!(
                "\"{asked}\" was not matched. FDA's table prints these biomarkers: {}.",
                cells.collect::<Vec<_>>().join("; ")
            ))
        };
        let mut sources = Vec::new();
        for (source, leg) in [
            (Source::Hgnc, Some(&self.hgnc)),
            (Source::Ncit, self.ncit.as_ref()),
        ] {
            let Some(leg) = leg else { continue };
            let error = failed
                .filter(|(at, _)| *at == source)
                .map(|(_, error)| error);
            let row = status::source(source, leg.take_report(), error);
            if row.state != SourceState::Ok {
                status::unread(out, biodata::text!("/page/total"), source);
            }
            sources.push(row);
        }
        (note, sources)
    }

    /// How the cells print a name, where that spelling isn't searched yet.
    fn new_in(&self, name: &str) -> Vec<Box<str>> {
        let mut new = fda_cdx::spellings(self.cells, name);
        new.retain(|new| {
            let known = |old: &str| old.trim().eq_ignore_ascii_case(new);
            !known(self.asked.as_str()) && !self.printed.iter().any(|old| known(old))
        });
        new
    }

    fn concepts(&mut self, name: &str) -> Read<Vec<ncit::Marker>> {
        let (cx, deadline) = (self.cx, self.deadline);
        let open = || cx.fetch.leg(&ncit::SPEC, deadline).fresh(cx.fresh);
        let leg = self.ncit.get_or_insert_with(open);
        at(Source::Ncit, ncit::markers_named(leg, name))
    }

    fn names(&mut self, out: &mut Outcome) -> Read<()> {
        let mapped = at(Source::Hgnc, named_gene(&self.hgnc, self.asked))?;
        out.include_refusals(mapped.refusals);
        status::append(&mut out.problems, mapped.problems);
        let genes = match mapped.value {
            GeneResolution::Resolved { gene, .. } => vec![*gene],
            _ => self.by_concept()?,
        };
        let printed =
            |gene: &biodata::Gene| !fda_cdx::spellings(self.cells, gene.symbol.as_str()).is_empty();
        // A group of genes counts only when FDA prints all of them.
        if genes.len() > 1 && !genes.iter().all(printed) {
            return Ok(());
        }
        for gene in &genes {
            let symbol = gene.symbol.as_str();
            self.printed.extend(self.new_in(symbol));
            // HGNC alone calls TBCE HRD and SIL1 MSS, which FDA prints for other things. NCI
            // has to give the gene's protein the name too.
            let previous = gene.previous_symbols.iter().map(|name| name.as_str());
            let names = previous.chain(gene.aliases.iter().map(|name| name.as_str()));
            let names: Vec<_> = names.filter(|name| !self.new_in(name).is_empty()).collect();
            if names.is_empty() {
                continue;
            }
            let mut proteins = self.concepts(symbol)?;
            proteins.retain(|concept| concept.genes[1].contains(symbol));
            for name in names {
                if proteins.iter().any(|protein| has(&protein.own, name)) {
                    self.printed.extend(self.new_in(name));
                }
            }
        }
        Ok(())
    }

    /// The genes that every concept with the asked name leads to. When one concept has the name
    /// and is no gene's, such as MSI-H, collect its names instead.
    fn by_concept(&mut self) -> Read<Vec<biodata::Gene>> {
        let asked = self.asked.as_str();
        let mut found = self.concepts(asked)?;
        // NCI's own names count before a contributor's.
        if found.iter().any(|concept| has(&concept.own, asked)) {
            found.retain(|concept| has(&concept.own, asked));
        }
        if let [concept] = found.as_slice()
            && concept.genes.iter().all(|genes| genes.is_empty())
        {
            for name in &concept.names {
                // A name that a second concept has is no name of this one.
                if !self.new_in(name).is_empty() && self.concepts(name)?.len() == 1 {
                    self.printed.extend(self.new_in(name));
                }
            }
            return Ok(Vec::new());
        }
        let mut leads = Vec::new();
        for concept in &found {
            let mut genes = Vec::new();
            for symbols in &concept.genes {
                if !genes.is_empty() {
                    break;
                }
                for symbol in symbols {
                    // A family, such as "Receptor Gene", has no record at HGNC.
                    let kind = biodata::MatchKind::Symbol;
                    let gene = gene::one_by(&self.hgnc, KeyKind::Symbol, symbol, kind);
                    genes.extend(at(Source::Hgnc, gene)?.map(|(gene, _)| gene));
                }
            }
            leads.push(genes);
        }
        leads.dedup_by_key(|genes| genes.iter().map(|gene| gene.hgnc_id).collect::<Vec<_>>());
        Ok(leads.pop().filter(|_| leads.is_empty()).unwrap_or_default())
    }
}

/// Whether one of the names is this one, letter case, hyphens and spaces aside.
fn has(names: &[Box<str>], name: &str) -> bool {
    let key = hgnc::unmarked(name);
    names.iter().any(|own| hgnc::unmarked(own) == key)
}

/// The gene HGNC names by a biomarker, read as `get gene` reads it, then with hyphens and spaces
/// aside, such as PD L1 for PDL1.
fn named_gene(
    leg: &biomcp_fetch::Leg<'_>,
    asked: &biodata::Text,
) -> Result<biomcp_adapters::Mapped<GeneResolution>, biomcp_fetch::RequestError> {
    let mapped = gene::resolve(leg, &GeneInput::Text(asked.clone()))?;
    if !matches!(mapped.value, GeneResolution::NotFound {}) {
        return Ok(mapped);
    }
    let mut genes = gene::unmarked_genes(leg, asked.as_str())?;
    Ok(match (genes.pop(), genes.is_empty()) {
        (Some((gene, r#match)), true) => biomcp_adapters::Mapped {
            refusals: mapped.refusals,
            problems: mapped.problems,
            value: GeneResolution::Resolved {
                gene: Box::new(gene),
                r#match,
            },
        },
        _ => mapped,
    })
}

fn pivots(out: &mut Outcome, rows: &[biomcp_types::CompanionDiagnosticRow], fresh: bool) {
    let mut seen = HashSet::new();
    for row in rows {
        let owned = row.owned();
        for device in &owned.device_ids {
            if !(device.as_str().starts_with('P') || device.as_str().starts_with('K'))
                || !seen.insert(device.as_str().to_owned())
            {
                continue;
            }
            let mut parts = device.as_str().split('/');
            if let Some(base) = parts.next() {
                let source = if base.starts_with('K') {
                    biomcp_types::DiagnosticGetSource::Fda510k
                } else {
                    biomcp_types::DiagnosticGetSource::FdaPma
                };
                let get =
                    base.parse()
                        .map_err(|_| biomcp_types::QueryInvalid::new(&["id"]))
                        .and_then(|id| {
                            let supplement =
                                parts.next().map(str::parse).transpose().map_err(|_| {
                                    biomcp_types::QueryInvalid::new(&["supplement"])
                                })?;
                            biomcp_types::DiagnosticGet::new(id, source, supplement)
                        });
                if let Some(get) = crate::next::checked(get, source.source(), &mut out.problems) {
                    super::next::push(
                        out,
                        StepKind::Pivot,
                        &[get.source().source()],
                        Request::GetDiagnostic(get),
                        fresh,
                    );
                }
            }
        }
        for application in &owned.drug_applications {
            if seen.insert(application.as_str().to_owned())
                && let Some(id) = crate::next::checked(
                    application.as_str().parse(),
                    biomcp_types::Source::FdaCdx,
                    &mut out.problems,
                )
                && let Some(get) = crate::next::checked(
                    DrugGet::new(id, DrugSource::Drugsfda),
                    biomcp_types::Source::FdaCdx,
                    &mut out.problems,
                )
            {
                super::next::push(
                    out,
                    StepKind::Pivot,
                    &[get.source().source()],
                    Request::GetDrug(get),
                    fresh,
                );
            }
        }
    }
}
