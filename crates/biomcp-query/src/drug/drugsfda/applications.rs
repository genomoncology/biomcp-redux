//! Search Drugs@FDA applications by name, sponsor and submission order.
use super::super::{
    combined::{Attempt, Combination},
    empty, search_names, searched, widen,
};
use crate::{Ctx, Outcome, status};
use biomcp_adapters::drugsfda as source;
use biomcp_fetch::RequestError;
use biomcp_types::{
    DrugFdaCandidate, DrugFdaPage, DrugFdaSort, DrugPage, DrugSearch, ReplyBody, Source,
    SourceStatus,
};

/// How the names were searched, for the one notice.
const SEARCHED: &str = "one product query with exact aliases";
/// The one notice for a newest-first page: the source orders every match before it pages.
fn newest(total: Option<u64>) -> String {
    let matches = total.map_or("all matching applications".to_owned(), |n| {
        format!("all {n} matching applications")
    });
    format!(
        "--sort newest: openFDA orders {matches}, not just this page, by their latest submission \
         status date, newest first, ties by application number; applications with no dated \
         submission come last. latest_submission shows that submission, which is often a \
         labeling or efficacy supplement, not the original approval; original_approval gives \
         the original approval date."
    )
}
/// What a whole read found, for its notices; empty when openFDA paged the search itself.
#[derive(Clone, Copy, Default)]
struct Whole {
    matched: Option<u64>,
    read: Option<u64>,
    gap: Option<&'static str>,
    kinds: Option<source::Kinds>,
}

/// Drugs@FDA no longer holds some approvals from before 2004.
const BEFORE_2004: &str =
    "For years before 2004, Drugs@FDA no longer holds some approvals from that period.";

/// Some drugs on FDA's own list of novel drugs have no application in openFDA's file, no original
/// submission there, or another class.
const NOVEL_LEFT_OUT: &str = "Drugs@FDA leaves out some drugs that FDA approved as novel, or \
     doesn't mark them as novel, many of them withdrawn since, so a drug that is missing here may \
     still have been approved as a novel drug.";

/// Whether the requested approval window covers years before 2004.
fn includes_before_2004(query: &DrugSearch) -> bool {
    match (query.approved_from(), query.approved_to()) {
        (Some(from), _) => from.year() < 2004,
        (None, Some(_)) => true,
        (None, None) => false,
    }
}

/// Application-type words added when `--novel-drugs` narrows the native openFDA selector.
fn narrowed_scope(query: &DrugSearch) -> &'static str {
    use biomcp_types::LabelApplicationType::{Anda, Bla, Nda};
    if !query.novel_drugs() {
        return "";
    }
    let types = query.application_type();
    if types.is_empty() {
        return "NDA and BLA ";
    }
    if !types.contains(&Anda) {
        return "";
    }
    match (types.contains(&Nda), types.contains(&Bla)) {
        (true, true) => "NDA and BLA ",
        (true, false) => "NDA ",
        (false, true) => "BLA ",
        (false, false) => "",
    }
}

/// State the `--novel-drugs` rule in FDA's own words.
fn novel_drugs_rule(kept: u64) -> String {
    let tail = if kept > 0 {
        " Each id starts with its application type; original_submission gives FDA's class."
    } else {
        ""
    };
    format!(
        "--novel-drugs keeps original NDA and BLA approvals that FDA classes as Type 1 \
         (New Molecular Entity) or Type 1/4 (New Molecular Entity and New Combination), \
         excluding biosimilars and other classes. Counts are applications; FDA counts a drug \
         once even if it has more than one.{tail}"
    )
}

/// Notice when a whole read matches more applications than BioMCP reads.
fn too_large_notice(query: &DrugSearch, matched: u64, scope: &str) -> String {
    if by_date(query) {
        return format!(
            "{matched} {scope}applications have a submission dated in the approval window, more \
             than the {} BioMCP reads to find original approvals, so none are returned. Use a \
             shorter window, or add a drug name, --applicant or --application-type (nda,bla \
             leaves out generics).",
            source::WHOLE_MOST
        );
    }
    let action = if query.novel_drugs() {
        "filter or order by original approval"
    } else {
        "order or window by original approval"
    };
    let drop = if query.novel_drugs() {
        "--novel-drugs, --sort original-approval and the approval window"
    } else {
        "--sort original-approval and the approval window"
    };
    format!(
        "{matched} {scope}applications match, more than the {} BioMCP reads to {action}, so \
         none are returned. Narrow the search with a drug name or a longer --applicant, or \
         drop {drop} to page them in openFDA's own order.",
        source::WHOLE_MOST
    )
}

/// Notices for an approval window without `--novel-drugs`.
fn window_notices(
    query: &DrugSearch,
    read: &str,
    kept: u64,
    kinds: Option<source::Kinds>,
    notices: &mut Vec<String>,
) {
    notices.push(format!(
        "--approved-from/--approved-to: BioMCP read {read} and kept the {kept} whose \
         original_approval date falls in the window, inclusive; the total counts those."
    ));
    if by_date(query) && kept > 0 && query.sort().is_none() {
        notices
            .push("Rows come newest original_approval first, ties by application number.".into());
    }
    if let Some(kinds) = kinds.filter(|_| kept > 0) {
        let new_drugs = kinds.new_nda + kinds.new_biologic;
        let other = kept - new_drugs - kinds.other_biologic;
        notices.push(format!(
            "Of the {kept} kept, {new_drugs} are new drugs ({} NDAs and {} BLAs, FDA classes \
             Type 1 or Type 1/4), {} are other biologics (BLAs, biosimilars included) and \
             {other} are other NDAs or ANDAs. Counts are applications; FDA counts a drug once \
             even if it has more than one. Each id starts with its application type; \
             original_submission gives FDA's class.",
            kinds.new_nda, kinds.new_biologic, kinds.other_biologic
        ));
    }
}

/// Notices for a search filtered with `--novel-drugs`.
fn novel_notices(
    query: &DrugSearch,
    read: &str,
    kept: u64,
    kinds: Option<source::Kinds>,
    notices: &mut Vec<String>,
) {
    let kept_words = if kept > 0 {
        let parts = kinds.map_or_else(String::new, |k| {
            format!(" ({} NDAs and {} BLAs)", k.new_nda, k.new_biologic)
        });
        format!("the {kept} novel drug applications{parts}")
    } else {
        "0 novel drug applications".to_owned()
    };
    if query.approved_from().is_some() || query.approved_to().is_some() {
        notices.push(format!(
            "--approved-from/--approved-to with --novel-drugs: BioMCP read {read} and kept \
             {kept_words} whose original_approval date falls in the window, inclusive; the \
             total counts those."
        ));
        if by_date(query) && kept > 0 && query.sort().is_none() {
            notices.push(
                "Rows come newest original_approval first, ties by application number.".into(),
            );
        }
    } else {
        notices.push(format!(
            "--novel-drugs: BioMCP read {read} and kept {kept_words}; the total counts those."
        ));
    }
    notices.extend([novel_drugs_rule(kept), NOVEL_LEFT_OUT.to_owned()]);
}

/// How BioMCP ordered or windowed a whole read, which openFDA cannot do itself.
fn whole_notices(
    query: &DrugSearch,
    matched: u64,
    kept: u64,
    Whole {
        read, gap, kinds, ..
    }: Whole,
) -> Vec<String> {
    let by_date = by_date(query);
    let scope = narrowed_scope(query);
    if matched > source::WHOLE_MOST {
        return vec![too_large_notice(query, matched, scope)];
    }
    if by_date && matched == 0 {
        let mut notices = vec![
            "--approved-from/--approved-to: openFDA lists no matching application \
             with a submission dated in the window, so none was first approved in it."
                .to_owned(),
        ];
        if query.novel_drugs() {
            notices.extend([novel_drugs_rule(0), NOVEL_LEFT_OUT.to_owned()]);
        }
        if includes_before_2004(query) {
            notices.push(BEFORE_2004.to_owned());
        }
        return notices;
    }
    let matching = if by_date {
        format!("{scope}applications with a submission dated in the window")
    } else {
        format!("matching {scope}applications")
    };
    let read = match read {
        Some(read) if read < matched && gap.is_some() => {
            format!("only {read} distinct applications out of {matched} reported by openFDA")
        }
        Some(read) if read < matched => format!(
            "only {read} of the {matched} {matching}, because a later openFDA read \
             came back empty, so this reply is partial,"
        ),
        _ => format!("all {matched} {matching}"),
    };
    let mut notices = Vec::new();
    if query.sort() == Some(DrugFdaSort::OriginalApproval) {
        notices.push(format!(
            "--sort original-approval: openFDA cannot sort on one submission, so BioMCP read \
             {read} and ordered them by original_approval date, newest first, ties by \
             application number; applications without one come last."
        ));
    }
    let window = query.approved_from().is_some() || query.approved_to().is_some();
    if window && !query.novel_drugs() {
        window_notices(query, &read, kept, kinds, &mut notices);
    } else if query.novel_drugs() {
        novel_notices(query, &read, kept, kinds, &mut notices);
    }
    if includes_before_2004(query) {
        notices.push(BEFORE_2004.to_owned());
    }
    notices.extend(gap.map(str::to_owned));
    notices
}

fn empty_match(page: &source::Page) -> bool {
    page.matched.unwrap_or(page.total) == 0
}

fn ingredient_page(
    leg: &biomcp_fetch::Leg<'_>,
    query: &DrugSearch,
    terms: String,
) -> (Result<source::Page, RequestError>, bool) {
    let page = source::search_ingredients(
        leg,
        terms,
        query.applicant(),
        query.limit(),
        query.offset(),
        order(query),
    );
    let empty = page.as_ref().is_ok_and(empty_match);
    (page, empty)
}

pub(in crate::drug) fn search(cx: &Ctx<'_>, query: &DrugSearch) -> Outcome {
    let mut out = empty(
        (DrugFdaPage {
            items: Box::default(),
            total: 0,
            source_updated: None,
        })
        .with_query(query.clone()),
    );
    let command = cx.fetch.command_deadline(cx.budget);
    let mut deadline = command.deadline();
    let fits = |names: &[biomcp_types::SearchName]| {
        source::names_fit((names, query.query(), &[]), query.applicant(), order(query))
    };
    let leg = cx.fetch.leg(&source::SPEC, deadline).fresh(cx.fresh);
    let fetch = |terms| ingredient_page(&leg, query, terms);
    let mut attempt = Attempt::search(&leg, query, fetch);
    let mut widened = None;
    let mut result = match attempt.page.take() {
        Some(result) => result,
        None => match widen::begin(cx, query, &mut deadline, fits, &mut out) {
            widen::Start::Typed => source::search(
                &leg,
                query.query().map(search_names::as_typed).as_ref(),
                query.applicant(),
                query.limit(),
                query.offset(),
                order(query),
            ),
            widen::Start::Widened(mut saved) => {
                let result = widened_page(&leg, query, &mut saved);
                widened = Some(saved);
                result
            }
            widen::Start::Answered => return out,
        },
    };
    // A hyphen can belong to one name. Only revisit a miss, and require FDA
    // to attest each ingredient just as for a space-separated query.
    if result.as_ref().is_ok_and(empty_match)
        && let Some(terms) = attempt.separated(&leg, query)
    {
        result = fetch(terms).0;
        widened = None;
    }
    let (page, error) = match result.and_then(|page| Ok((rows(query, &page)?, page))) {
        Ok(page) => (Some(page), None),
        Err(error) => (None, Some(error)),
    };
    let (mut total, mut whole) = (None, Whole::default());
    out.local = error.or(attempt.error).and_then(status::local);
    out.sources
        .push(status::source(Source::Drugsfda, attempt.finish(leg), error));
    if let Some((items, page)) = page {
        describe(&mut out, &page, attempt.combined.as_ref());
        out.include_refusals(page.refusals);
        total = Some(page.total);
        whole = Whole {
            matched: page.matched,
            read: page.read,
            gap: page.read_gap,
            kinds: page.kinds,
        };
        // Later pages keep this page's names, so the snapshot is kept only for an answer.
        let sent = widen::retain(cx, query, widened.as_ref(), deadline, true, &mut out);
        reply_page(&sent, cx.fresh, page, items, &mut out);
    }
    notices(query, total, whole, &mut out);
    if let Some(saved) = widened {
        if !saved.ingredients.is_empty()
            && let Some(report) = out.sources.first_mut()
        {
            report.guide(format!(
                "Also searched for applications listing {}. Ingredients may appear in different products in one application or alongside other ingredients.",
                super::super::resolve::listed(&saved.ingredients)
            ));
        }
        widen::finish(query, saved, SEARCHED, &mut out);
    }
    attempt.explain(&mut out);
    command.finish(deadline.remaining());
    out
}

fn describe(out: &mut Outcome, page: &source::Page, combined: Option<&Combination>) {
    if let Some(c) = combined
        && let Some(report) = out.sources.first_mut()
    {
        let extra = page
            .records
            .iter()
            .filter(|row| {
                row.products()
                    .iter()
                    .flat_map(|p| p.active_ingredients.iter())
                    .filter_map(|a| a.name.as_ref())
                    .any(|name| c.has_extra(name.as_str()))
            })
            .map(|row| row.header().id.to_string())
            .collect::<Vec<_>>();
        c.guide(report, &extra);
    }
    if page
        .read
        .zip(page.matched)
        .is_some_and(|(read, matched)| read < matched)
    {
        status::unread(out, biodata::text!("/page"), Source::Drugsfda);
    }
    // Too many matches to order: the source answered, but this search has no rows.
    if page.matched.is_some_and(|n| n > source::WHOLE_MOST)
        && let Some(report) = out
            .sources
            .iter_mut()
            .find(|s| s.source == Source::Drugsfda)
    {
        report.set_status(SourceStatus::Failed(Some(biomcp_types::Reason::TooLarge)));
    }
}

/// One page's rows; an approval window or `--novel-drugs` adds each row's whole original
/// submission.
fn rows(query: &DrugSearch, page: &source::Page) -> Result<Box<[DrugFdaCandidate]>, RequestError> {
    let original =
        query.approved_from().is_some() || query.approved_to().is_some() || query.novel_drugs();
    page.records
        .iter()
        .map(|row| {
            let mut candidate = if original {
                row.approved_candidate()?
            } else {
                row.candidate()
            };
            candidate.identity.url = Some(source::application_url(&candidate.id)?);
            Ok(candidate)
        })
        .collect()
}

fn reply_page(
    sent: &DrugSearch,
    fresh: bool,
    page: source::Page,
    items: Box<[DrugFdaCandidate]>,
    out: &mut Outcome,
) {
    out.problems.extend(page.problems);
    searched(
        sent,
        fresh,
        DrugPage {
            items: page.records.iter().map(|r| r.header()).collect(),
            total: Some(page.total),
            application_type_matched: None,
            application_type_not_stated: None,
        },
        out,
    );
    out.body = (DrugFdaPage {
        items,
        total: page.total,
        source_updated: page.updated.map(Into::into),
    })
    .with_query(sent.clone());
}

/// Whether the approval window alone selects applications.
fn by_date(query: &DrugSearch) -> bool {
    query.query().is_none() && query.applicant().is_none()
}

/// The adapter's order and window for this search.
fn order(query: &DrugSearch) -> source::Order<'_> {
    let by_date = by_date(query);
    source::Order {
        // Approvals in a date range alone are a list of news, so they come newest first.
        sort: query
            .sort()
            .or(by_date.then_some(DrugFdaSort::OriginalApproval)),
        approved_from: query.approved_from(),
        approved_to: query.approved_to(),
        application_types: query.application_type(),
        novel_drugs: query.novel_drugs(),
        by_date,
    }
}

/// State the applicant prefix searched and any requested order on the source.
fn notices(query: &DrugSearch, total: Option<u64>, whole: Whole, out: &mut Outcome) {
    let Some(report) = out.sources.first_mut() else {
        return;
    };
    let applicant = query.applicant().map(|applicant| {
        let prefix = source::applicant_prefix(applicant);
        if prefix.is_empty() {
            // openFDA refuses every character of this applicant, so it matched no sponsor (0841).
            return "--applicant held no letter or digit openFDA accepts, so it matched no sponsor."
                .into();
        }
        format!("--applicant matches sponsor names starting with {prefix:?}, ignoring letter case.")
    });
    let sort = (query.sort() == Some(DrugFdaSort::Newest)).then(|| newest(whole.matched.or(total)));
    let whole = whole
        .matched
        .map(|n| whole_notices(query, n, total.unwrap_or(0), whole));
    for message in applicant
        .into_iter()
        .chain(sort)
        .chain(whole.into_iter().flatten())
    {
        report
            .notices
            .push(biomcp_types::SourceNotice::RequestGuidance {
                data_date: None,
                message: message.into(),
                retry_after_seconds: None,
            });
    }
}

/// Search the name group at its step; after a refusal, search the typed name alone and keep it.
fn widened_page(
    leg: &biomcp_fetch::Leg<'_>,
    query: &DrugSearch,
    saved: &mut widen::Saved<source::NameStep>,
) -> Result<source::Page, RequestError> {
    if !saved.ingredients.is_empty()
        && !source::names_fit(
            (&saved.names, query.query(), &saved.ingredients),
            query.applicant(),
            order(query),
        )
    {
        saved.omit_ingredients();
    }
    let page = (query.limit(), query.offset());
    let (result, step) = source::search_widened(
        leg,
        (&saved.names, query.query(), &saved.ingredients),
        query.applicant(),
        page,
        saved.step,
        order(query),
    );
    saved.step = Some(step);
    if (saved.names.len() < 2 && saved.ingredients.is_empty())
        || !search_names::rejected(result.as_ref().err())
    {
        return result;
    }
    saved.reject(query);
    let (result, step) = source::search_widened(
        leg,
        (&saved.names, query.query(), &saved.ingredients),
        query.applicant(),
        page,
        None,
        order(query),
    );
    saved.step = Some(step);
    result
}
