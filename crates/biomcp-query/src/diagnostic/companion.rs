use crate::{Action, Bundle, Ctx, Outcome, gene, status};
use biomcp_adapters::{fda_cdx, hgnc};
use biomcp_types::Paged;
use biomcp_types::ReplyBody;
use biomcp_types::{
    DiagnosticCompanion, DiagnosticSearch, DrugGet, DrugSource, GeneInput, GeneResolution,
    PageInfo, Request, Source, SourceState, Status, StepKind,
};
use std::collections::HashSet;

pub(super) fn search(cx: &Ctx<'_>, q: &DiagnosticSearch) -> Outcome {
    let echo = q;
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
    let leg = cx.fetch.leg(&fda_cdx::SPEC, deadline);
    let mut other = None;
    let error = match fda_cdx::search(&leg, q) {
        Ok(page) => {
            let q = page
                .info
                .content_revision
                .as_deref()
                .and_then(|v| v.parse().ok())
                .map_or_else(|| q.clone(), |v| q.with_bundle_revision(v));
            pivots(&mut out, &page.items, cx.fresh);
            let returned = page.items.len() as u32;
            if u64::from(q.offset()) + u64::from(returned) < page.total {
                super::next::push(
                    &mut out,
                    StepKind::Page,
                    &[q.source().source()],
                    Request::SearchDiagnostic(q.at_offset(q.offset() + returned)),
                    cx.fresh,
                );
            }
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
            .with_query(echo.clone());
            other = spellings(cx, &q, &leg, deadline, &mut out, page.total);
            None
        }
        Err(error) => Some(error),
    };
    out.local = error.and_then(status::local);
    let mut source = status::source(Source::FdaCdx, leg.finish(), error);
    if error.is_none() && q.biomarker().is_some() {
        source.guide(fda_cdx::BIOMARKER_SCOPE);
    }
    let other = other.map(|(text, hgnc)| (source.guide(text), hgnc).1);
    if matches!(source.state, SourceState::Stale) && out.status() == Status::Complete {
        crate::status::item(&mut out, true, false, true);
    }
    if crate::next::wants_sync(&source) {
        out.next.push(crate::next::Step::new(
            StepKind::Sync,
            &[biomcp_types::Source::FdaCdx],
            Action::Sync {
                bundle: Bundle::FDA_CDX,
            },
        ));
    }
    out.sources.push(source);
    out.sources.extend(other);
    // HGNC only finds other spellings to offer; FDA's table alone answers the search.
    status::search_for(&mut out, &[Source::FdaCdx]);
    command.finish(deadline.remaining());
    out
}
/// A biomarker FDA does not use whole may be a gene name FDA spells another way, such as
/// CD274 or PDL1 for FDA's PD-L1. HGNC names the gene's other spellings; the reply offers
/// those that find rows in the same snapshot, and says so, rather than searching them itself.
fn spellings(
    cx: &Ctx<'_>,
    q: &DiagnosticSearch,
    cdx: &biomcp_fetch::Leg<'_>,
    deadline: biomcp_fetch::Deadline<'_>,
    out: &mut Outcome,
    total: u64,
) -> Option<(String, biomcp_types::SourceOutcome)> {
    let asked = q.biomarker().filter(|_| total == 0)?;
    let leg = cx.fetch.leg(&hgnc::SPEC, deadline).fresh(cx.fresh);
    let resolved = gene::resolve(&leg, &GeneInput::Text(asked.clone()));
    let report = status::source(Source::Hgnc, leg.finish(), resolved.as_ref().err().copied());
    let gene = match resolved {
        Ok(mapped) => {
            out.include_refusals(mapped.refusals);
            status::append(&mut out.problems, mapped.problems);
            match mapped.value {
                GeneResolution::Resolved { gene, .. } => gene,
                _ => return Some((unmatched(asked), report)),
            }
        }
        // The HGNC row in sources says why no other spelling was offered.
        Err(_) => return Some((unmatched(asked), report)),
    };
    let names = std::iter::once(gene.symbol.as_str())
        .chain(gene.previous_symbols.iter().map(|v| v.as_str()))
        .chain(gene.aliases.iter().map(|v| v.as_str()));
    let mut offered: Vec<&str> = Vec::new();
    for name in names {
        if name.eq_ignore_ascii_case(asked.as_str())
            || offered.iter().any(|o| o.eq_ignore_ascii_case(name))
        {
            continue;
        }
        let text = crate::next::checked(biodata::Text::new(name), Source::Hgnc, &mut out.problems);
        let Some(other) = text.and_then(|text| {
            crate::next::checked(q.with_biomarker(text), Source::FdaCdx, &mut out.problems)
        }) else {
            continue;
        };
        if fda_cdx::search(cdx, &other).is_ok_and(|page| page.total > 0) {
            offered.push(name);
            super::next::push(
                out,
                StepKind::Configure,
                &[Source::FdaCdx],
                Request::SearchDiagnostic(other),
                cx.fresh,
            );
        }
    }
    let mut message = unmatched(asked);
    if !offered.is_empty() {
        message.push_str(&format!(
            " Names of HGNC gene {} that FDA's table uses: {}; next searches each.",
            gene.symbol.as_str(),
            offered.join(" or ")
        ));
    }
    Some((message, report))
}
fn unmatched(asked: &biodata::Text) -> String {
    format!(
        "No row names \"{}\" whole: the biomarker filter matches FDA's own wording.",
        asked.as_str()
    )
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
