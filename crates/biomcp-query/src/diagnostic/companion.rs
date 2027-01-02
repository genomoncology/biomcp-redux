use crate::{Action, Bundle, Ctx, Outcome, gene, status};
use biodata::MatchKind;
use biodata::PurpleBookLicensedProduct;
use biomcp_adapters::{fda_cdx, hgnc, ncit, purple_book};
use biomcp_fetch::KeyKind;
use biomcp_types::Paged;
use biomcp_types::ReplyBody;
use biomcp_types::{
    DiagnosticCompanion, DiagnosticSearch, DrugGet, DrugSource, GeneInput, GeneResolution,
    PageInfo, Request, Source, SourceState, Status, StepKind,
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
    let mut marker = Marker::default();
    let mut drug_notices = Vec::new();
    let look_up = |printed: &fda_cdx::Printed<'_>| {
        if let Some(asked) = q.biomarker() {
            marker = Marker::look_up(cx, asked, deadline, printed);
        }
        marker.printed.clone()
    };
    let mut wording = None;
    let error = match fda_cdx::search(&leg, q, products, look_up) {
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
            if let Some(asked) = q.biomarker() {
                wording = Some(marker.report(asked, page.total));
                offer_shared(cx, &pinned, &marker.shared, &mut out);
            }
            None
        }
        Err(error) => Some(error),
    };
    if let Some(refusals) = marker.refusals {
        out.include_refusals(refusals);
    }
    status::append(&mut out.problems, std::mem::take(&mut marker.problems));
    out.local = error.and_then(status::local);
    let mut source = status::source(Source::FdaCdx, leg.finish(), error);
    if error.is_none() && q.biomarker().is_some() {
        source.guide(fda_cdx::BIOMARKER_SCOPE);
    }
    let joined = !drug_notices.is_empty();
    for notice in drug_notices {
        source.guide(notice);
    }
    if let Some((note, unfinished)) = wording {
        if let Some(note) = note {
            source.guide(note);
        }
        if unfinished {
            status::unread(&mut out, biodata::text!("/page/total"), Source::FdaCdx);
        }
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
    out.sources.extend(marker.sources);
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
/// What HGNC and the NCI Thesaurus say a typed biomarker is, and the other spellings of it that
/// FDA's table prints (1755). FDA's spelling and the typed one are the same marker when HGNC gives
/// both to one gene, or NCI's own exact-name search gives both to one concept and to no other.
/// NCI is asked when HGNC lists no one gene by the typed text, or lists one that the table does
/// not print. NCI may tie its concept to a gene: the gene's own record, a product the gene
/// encodes, or a group of genes with its members.
#[derive(Default)]
struct Marker {
    /// FDA's other spellings of the marker, whose rows the search includes.
    printed: Vec<Box<str>>,
    /// FDA's spellings of a name that NCI does not give to the marker alone: offered, not searched.
    shared: Vec<Box<str>>,
    /// What the sources say the typed text is.
    known: Option<String>,
    /// How many concepts NCI gives the typed text, when no source says what it is.
    concepts: Option<u64>,
    /// A source the caller switched off, so it was never asked.
    off: Option<Source>,
    /// Every biomarker cell of FDA's table, for a reply that matched no wording.
    cells: Vec<Box<str>>,
    sources: Vec<biomcp_types::SourceOutcome>,
    refusals: Option<biomcp_adapters::Refusal>,
    problems: Vec<biomcp_types::Problem>,
}

type Read<T = ()> = Result<T, (Source, biomcp_fetch::RequestError)>;

/// HGNC's leg, and NCI's, which opens when NCI is first asked: its time limit starts then, after
/// HGNC's set has been read, which on a first call is a long download.
struct Legs<'l, 'c> {
    cx: &'l Ctx<'c>,
    deadline: biomcp_fetch::Deadline<'c>,
    genes: biomcp_fetch::Leg<'c>,
    thesaurus: std::cell::OnceCell<biomcp_fetch::Leg<'c>>,
}

impl<'c> Legs<'_, 'c> {
    fn thesaurus(&self) -> &biomcp_fetch::Leg<'c> {
        self.thesaurus
            .get_or_init(|| gene::ncit_leg(self.cx, self.deadline))
    }
    fn thesaurus_off(&self) -> bool {
        self.cx.fetch.disabled(Source::Ncit)
    }
}

fn at_hgnc(error: biomcp_fetch::RequestError) -> (Source, biomcp_fetch::RequestError) {
    (Source::Hgnc, error)
}
fn at_ncit(error: biomcp_fetch::RequestError) -> (Source, biomcp_fetch::RequestError) {
    (Source::Ncit, error)
}

impl Marker {
    fn look_up<'c>(
        cx: &Ctx<'c>,
        asked: &biodata::Text,
        deadline: biomcp_fetch::Deadline<'c>,
        printed: &fda_cdx::Printed<'_>,
    ) -> Self {
        let mut found = Self {
            cells: printed.cells(),
            ..Self::default()
        };
        if cx.fetch.disabled(Source::Hgnc) {
            found.off = Some(Source::Hgnc);
            return found;
        }
        let legs = Legs {
            cx,
            deadline,
            genes: cx.fetch.leg(&hgnc::SPEC, deadline).fresh(cx.fresh),
            thesaurus: std::cell::OnceCell::new(),
        };
        let read = found.read(&legs, asked, printed);
        let failed = |source| read.err().filter(|(at, _)| *at == source).map(|(_, e)| e);
        let row = status::source(Source::Hgnc, legs.genes.finish(), failed(Source::Hgnc));
        found.sources.push(row);
        if let Some(thesaurus) = legs.thesaurus.into_inner() {
            let row = status::source(Source::Ncit, thesaurus.finish(), failed(Source::Ncit));
            found.sources.push(row);
        }
        found
    }

    fn read(
        &mut self,
        legs: &Legs<'_, '_>,
        asked: &biodata::Text,
        printed: &fda_cdx::Printed<'_>,
    ) -> Read {
        let genes = &legs.genes;
        let mapped = named_gene(genes, asked).map_err(at_hgnc)?;
        self.refusals = Some(mapped.refusals);
        status::append(&mut self.problems, mapped.problems);
        let gene = match mapped.value {
            GeneResolution::Resolved { gene, .. } => Some(gene),
            _ => None,
        };
        if let Some(gene) = &gene {
            self.known = Some(format!(
                "\"{}\" names HGNC gene {}",
                asked.as_str(),
                gene.symbol
            ));
            self.gene_names(legs, printed, gene, asked)?;
            // The table prints the gene: HGNC settled the name.
            if !self.printed.is_empty() || !printed.spellings(asked.as_str()).is_empty() {
                return Ok(());
            }
            if legs.thesaurus_off() {
                self.off = Some(Source::Ncit);
                return Ok(());
            }
            // The table may print the gene by a name only NCI gives it, such as its protein's.
            let thesaurus = legs.thesaurus();
            let number = gene.hgnc_id.to_string();
            let names = ncit::names_tied(thesaurus, asked.as_str(), &number);
            for name in names.map_err(at_ncit)? {
                for spelling in printed.spellings(&name) {
                    if self.has(&spelling, asked) {
                        continue;
                    }
                    let ties = ncit::gene_ties(thesaurus, &spelling, &number);
                    let (tied, all) = ties.map_err(at_ncit)?;
                    self.keep(spelling, all > 0 && tied == all);
                }
            }
            return Ok(());
        }
        if legs.thesaurus_off() {
            self.off = Some(Source::Ncit);
            return Ok(());
        }
        let thesaurus = legs.thesaurus();
        let named = ncit::marker_named(thesaurus, asked.as_str()).map_err(at_ncit)?;
        self.concepts = Some(named.concepts);
        let Some(marker) = named.marker else {
            return Ok(());
        };
        let mut tied = Vec::new();
        for number in &marker.genes {
            let gene = gene::one_by(genes, KeyKind::Id, number, MatchKind::HgncId);
            tied.extend(gene.map_err(at_hgnc)?.map(|(gene, _)| gene));
        }
        // A product that NCI says several genes encode is no one gene's.
        if marker.tie != Some(ncit::GeneTie::Members) && tied.len() != 1 {
            tied.clear();
        }
        let symbols: Vec<_> = tied.iter().map(|gene| gene.symbol.as_str()).collect();
        let tie = match (marker.tie, symbols.as_slice()) {
            (_, []) | (None, _) => String::new(),
            (Some(ncit::GeneTie::Record), _) => format!(", HGNC gene {}", symbols.join(", ")),
            (Some(ncit::GeneTie::Under), _) => {
                format!(", a record under HGNC gene {}", symbols.join(", "))
            }
            (Some(ncit::GeneTie::Product), _) => {
                format!(", a product of HGNC gene {}", symbols.join(", "))
            }
            (Some(ncit::GeneTie::Members), _) => format!(
                ", a group of {} HGNC genes: {}. This answer is for all of them",
                symbols.len(),
                symbols.join(", ")
            ),
        };
        self.known = Some(format!(
            "The NCI Thesaurus gives \"{}\" to one concept, {} ({}){tie}",
            asked.as_str(),
            marker.name,
            marker.code
        ));
        // The gene's own names first: HGNC's symbol counts whatever else NCI gives it to.
        for gene in &tied {
            self.gene_names(legs, printed, gene, asked)?;
        }
        for name in &marker.names {
            for spelling in printed.spellings(name) {
                if self.has(&spelling, asked) {
                    continue;
                }
                let only = ncit::names_only(thesaurus, &spelling, &marker.code);
                self.keep(spelling, only.map_err(at_ncit)?);
            }
        }
        Ok(())
    }

    /// FDA's spellings of the gene's symbol, previous symbols and aliases. One counts when HGNC
    /// gives FDA's spelling to this gene and to no other. HGNC's aliases hold words that FDA
    /// prints for other things, such as HRD and MSS: a spelling of an alias or a previous symbol
    /// counts only when every concept that NCI gives it is tied to this gene.
    fn gene_names(
        &mut self,
        legs: &Legs<'_, '_>,
        printed: &fda_cdx::Printed<'_>,
        gene: &biodata::Gene,
        asked: &biodata::Text,
    ) -> Read {
        let genes = &legs.genes;
        let symbol = std::iter::once((gene.symbol.as_str(), true));
        let previous = gene
            .previous_symbols
            .iter()
            .map(|name| (name.as_str(), false));
        let aliases = gene.aliases.iter().map(|name| (name.as_str(), false));
        for (name, symbol) in symbol.chain(previous).chain(aliases) {
            for spelling in printed.spellings(name) {
                if self.has(&spelling, asked) {
                    continue;
                }
                if !same_gene(genes, &spelling, gene).map_err(at_hgnc)? {
                    continue;
                }
                if symbol || spelling.eq_ignore_ascii_case(gene.symbol.as_str()) {
                    self.keep(spelling, true);
                } else if legs.thesaurus_off() {
                    self.off = Some(Source::Ncit);
                    self.keep(spelling, false);
                } else {
                    let number = gene.hgnc_id.to_string();
                    let ties = ncit::gene_ties(legs.thesaurus(), &spelling, &number);
                    let (tied, all) = ties.map_err(at_ncit)?;
                    self.keep(spelling, all > 0 && tied == all);
                }
            }
        }
        Ok(())
    }

    fn has(&self, spelling: &str, asked: &biodata::Text) -> bool {
        let mut known = self.printed.iter().chain(&self.shared);
        spelling.eq_ignore_ascii_case(asked.as_str().trim()) || known.any(|k| **k == *spelling)
    }

    fn keep(&mut self, spelling: Box<str>, alone: bool) {
        if alone {
            self.printed.push(spelling);
        } else {
            self.shared.push(spelling);
        }
    }

    /// What the reply says about the asked wording, and whether the total is unfinished: a search
    /// that found no row is settled only when a source says what the typed text is and FDA's
    /// table prints none of that marker's names.
    fn report(&self, asked: &biodata::Text, total: u64) -> (Option<String>, bool) {
        let asked = asked.as_str();
        let unread = |row: &&biomcp_types::SourceOutcome| row.state == SourceState::Failed;
        if let Some(row) = self.sources.iter().find(unread) {
            let name = match row.source {
                Source::Hgnc => "HGNC",
                _ => "The NCI Thesaurus",
            };
            let note = format!(
                "{name} could not be read, so rows that print \"{asked}\" under another name are \
                 missing from the results and the total."
            );
            return (Some(note), false);
        }
        let off = self.off.map(|source| match source {
            Source::Hgnc => "HGNC",
            _ => "the NCI Thesaurus",
        });
        let mut note = match (&self.known, off, self.concepts) {
            (Some(known), _, _) => match (self.printed.as_slice(), total) {
                ([], 0) => format!("{known}. FDA's table prints none of its names."),
                ([], _) => format!("{known}. FDA's table prints none of its other names."),
                (printed, _) => format!(
                    "{known}. Rows that FDA's table prints as {} are included.",
                    printed.join(" or ")
                ),
            },
            (None, Some(_), _) if total > 0 => return (None, false),
            (None, Some(name), _) => format!(
                "No row names \"{asked}\" whole. Its other names were not searched because \
                 {name} is switched off."
            ),
            (None, None, Some(0) | None) => {
                format!("Neither HGNC nor the NCI Thesaurus lists \"{asked}\" as one marker.")
            }
            (None, None, Some(count)) => format!(
                "HGNC lists no one gene \"{asked}\", and the NCI Thesaurus gives the name to \
                 {count} concepts, so no other spelling was searched."
            ),
        };
        if !self.shared.is_empty() {
            let why = match off {
                Some(name) if self.known.is_some() => format!("{name} is switched off, so"),
                _ => "the NCI Thesaurus gives that name to something else too, so".to_owned(),
            };
            note.push_str(&format!(
                " FDA's table also prints {}; {why} its rows are not included, and next \
                 searches each.",
                self.shared.join(" or ")
            ));
        }
        let unasked = self.known.is_some() && off.is_some() && self.shared.is_empty();
        if let (Some(name), true, 0) = (off, unasked, total) {
            note.push_str(&format!(
                " Its other names were not searched because {name} is switched off."
            ));
        }
        let unsettled =
            total == 0 && (self.known.is_none() || !self.shared.is_empty() || off.is_some());
        if unsettled && self.known.is_none() && off.is_none() {
            note.push_str(&format!(
                " No row names it whole. FDA's table prints these biomarkers: {}.",
                self.cells.join("; ")
            ));
        }
        (Some(note), unsettled)
    }
}

/// One next search for each spelling that FDA's table prints and the reply did not search.
fn offer_shared(cx: &Ctx<'_>, q: &DiagnosticSearch, shared: &[Box<str>], out: &mut Outcome) {
    for spelling in shared {
        let text = crate::next::checked(
            biodata::Text::new(spelling),
            Source::FdaCdx,
            &mut out.problems,
        );
        let other = text.and_then(|text| {
            crate::next::checked(q.with_biomarker(text), Source::FdaCdx, &mut out.problems)
        });
        if let Some(other) = other {
            super::next::push(
                out,
                StepKind::Configure,
                &[Source::FdaCdx],
                Request::SearchDiagnostic(other),
                cx.fresh,
            );
        }
    }
}

/// The gene HGNC names by a biomarker, read as `get gene` reads it, then with hyphens and spaces
/// aside, such as PD L1 for PDL1.
/// Whether HGNC resolves one of FDA's spellings to this gene and no other.
fn same_gene(
    leg: &biomcp_fetch::Leg<'_>,
    spelling: &str,
    gene: &biodata::Gene,
) -> Result<bool, biomcp_fetch::RequestError> {
    match biodata::Text::new(spelling) {
        Ok(text) => Ok(matches!(
            named_gene(leg, &text)?.value,
            GeneResolution::Resolved { gene: other, .. } if other.hgnc_id == gene.hgnc_id
        )),
        // What is not text is no name HGNC lists.
        Err(_) => Ok(false),
    }
}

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
