//! Return matching FDA application summaries or a page of presentation rows.
use crate::{Ctx, Outcome, status};
use biomcp_adapters::purple_book;
use biomcp_types::{
    DrugPurpleBookPage, DrugPurpleBookProducts, DrugSearch, Paged, PurpleBookPresentation,
    ReplyBody, Request, Source, StepKind,
};

const SOURCE: Source = Source::PurpleBook;

pub(crate) fn search(cx: &Ctx<'_>, query: &DrugSearch) -> Outcome {
    let details = query.purple_book_presentations();
    let mut out = status::empty(if details {
        DrugPurpleBookPage::into_reply(query.clone(), None)
    } else {
        DrugPurpleBookProducts::into_reply(query.clone(), None)
    });
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    let leg = cx.fetch.leg(&purple_book::SPEC, deadline).fresh(cx.fresh);
    let candidate = super::combined::Combination::candidate(query);
    let result = purple_book::search_with_ingredients(&leg, query, |own| {
        candidate
            .as_ref()
            .is_some_and(|c| c.confirmed(own).is_some())
    });
    let error = result.as_ref().err().copied();
    out.local = error.and_then(status::local);
    let mut source = status::source(SOURCE, leg.finish(), error);
    match result {
        Ok(purple_book::SnapshotSearch {
            release_month,
            rows,
            ingredients_known,
            notice,
        }) => {
            source.notices.push(notice);
            if let Some(candidate) = candidate {
                describe(query, &rows, &candidate, ingredients_known, &mut source);
            }
            if details {
                presentations(&mut out, query, cx.fresh, release_month, rows);
            } else {
                products(&mut out, query, cx.fresh, release_month, &rows);
            }
            if let Some(page) = &out.page {
                source.count = Some(page.total);
                source.retrieved_count = Some(page.returned);
            }
        }
        Err(_) => source.notices.push(purple_book::unavailable_notice()),
    }
    out.sources.push(source);
    status::search(&mut out);
    command.finish(deadline.remaining());
    out
}

fn describe(
    query: &DrugSearch,
    rows: &[PurpleBookPresentation],
    candidate: &super::combined::Combination,
    ingredients_known: bool,
    source: &mut biomcp_types::SourceOutcome,
) {
    let names = |row: &PurpleBookPresentation| {
        let proper =
            biomcp_types::biologic_suffix_base(&row.proper_name).unwrap_or(&row.proper_name);
        super::combined::split(proper)
    };
    let Some(c) = rows.iter().find_map(|row| {
        let parts = names(row);
        candidate.confirmed(|name| {
            parts
                .iter()
                .any(|part| biomcp_adapters::openfda_ingredients::begins(part, name))
        })
    }) else {
        if ingredients_known || super::combined::explicit(query) {
            super::combined::fallback(source);
        }
        return;
    };
    let extra = |row: &&PurpleBookPresentation| names(row).len() > c.parts.len();
    let id = |row: &PurpleBookPresentation| row.bla.to_string();
    let extra = if query.purple_book_presentations() {
        rows.iter()
            .skip(query.offset() as usize)
            .take(query.limit() as usize)
            .filter(extra)
            .map(id)
            .collect()
    } else {
        rows.iter()
            .filter(extra)
            .map(id)
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>()
    };
    c.guide(source, &extra);
}

fn presentations(
    out: &mut Outcome,
    query: &DrugSearch,
    fresh: bool,
    release_month: biodata::SourceReleaseDate,
    rows: Vec<PurpleBookPresentation>,
) {
    let total = rows.len() as u64;
    let offset = query.offset();
    let items: Box<[_]> = rows
        .into_iter()
        .skip(offset as usize)
        .take(query.limit() as usize)
        .collect();
    let returned = items.len() as u32;
    out.page = Some(status::page_info(offset, returned, total));
    if let Some(next) = offset
        .checked_add(returned)
        .filter(|next| returned > 0 && u64::from(*next) < total)
    {
        out.next.push(crate::next::Step::run(
            StepKind::Page,
            &[SOURCE],
            Request::SearchDrug(query.at_offset(next)),
            fresh,
        ));
    }
    out.body = DrugPurpleBookPage {
        release_month,
        total,
        items,
    }
    .with_query(query.clone());
}

fn products(
    out: &mut Outcome,
    query: &DrugSearch,
    fresh: bool,
    release_month: biodata::SourceReleaseDate,
    rows: &[PurpleBookPresentation],
) {
    let roster = purple_book::summarize(release_month, rows);
    out.page = Some(status::page_info(
        0,
        roster.items.len() as u32,
        roster.total,
    ));
    if let Some(details) =
        crate::next::checked(query.purple_book_details(), SOURCE, &mut out.problems)
    {
        out.next.push(crate::next::Step::run(
            StepKind::Section,
            &[SOURCE],
            Request::SearchDrug(details),
            fresh,
        ));
    }
    out.body = roster.with_query(query.clone());
}
