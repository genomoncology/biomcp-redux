//! Say when the label a name chose is not the whole answer: a name that matched brands only by
//! prefix, or an asked section the chosen label lacks while other labels under the same
//! name carry it (minoxidil's oral tablets carry a boxed warning; its topical labels do not).
use super::label_choice;
use super::resolve::{Rank, within};
use crate::{Ctx, Outcome, status};
use biomcp_adapters::{NamePageError, Refusal, openfda_label as source};
use biomcp_fetch::Deadline;
use biomcp_types::{DrugGet, DrugHeader, ReplyData, Request, Section, Source, Status, StepKind};

/// How many of the labels that carry the section are offered as next reads.
const OFFERED: usize = 5;

/// Settle a label read chosen by name, after the read.
pub(super) fn settle(
    cx: &Ctx<'_>,
    deadline: &Deadline<'_>,
    query: &DrugGet,
    candidates: &[(Rank, DrugHeader)],
    out: &mut Outcome,
) {
    label_choice::settle(candidates, out);
    // A label found by brand prefix is another product's label (Glucotrol XL for Glucotrol).
    if label_choice::prefixed(candidates).is_some() {
        partial(
            out,
            biodata::text!("/result/identity/name_resolution/reason"),
        );
    }
    elsewhere(&within(cx, deadline.remaining()), query, candidates, out);
}

fn partial(out: &mut Outcome, at: biodata::Text) {
    if out.status() == Status::Complete {
        status::item(out, true, false, true);
    }
    status::missing(out, at, Source::OpenfdaLabel, None);
}

/// The native heading a label read asked for, without any subsection.
fn asked(query: &DrugGet) -> Option<&'static str> {
    let asked = query.label_section()?.as_str();
    let field = asked
        .split_once(':')
        .map_or(asked, |(field, _)| field.trim());
    biomcp_types::openfda_label_field(field)
}

/// When the chosen label came back without the asked section and other labels share the
/// name, count those that carry it with one more name search, narrowed to the section.
fn elsewhere(cx: &Ctx<'_>, query: &DrugGet, candidates: &[(Rank, DrugHeader)], out: &mut Outcome) {
    let Some(heading) = asked(query) else {
        return;
    };
    let chosen = match &out.body {
        ReplyData::DrugLabel {
            body: Some(body), ..
        } if matches!(body.label, Section::Empty { .. }) => body.identity.id.to_string(),
        _ => return,
    };
    let total = candidates.len();
    if total < 2 {
        return;
    }
    let prefix = label_choice::prefixed(candidates).is_some();
    let Some(mut found) = carriers(cx, query, heading, prefix, out) else {
        let others = total - 1;
        let s = if others == 1 { "" } else { "s" };
        note(
            out,
            &format!(
                "could not check whether the {others} other label{s} under this name carry a {heading} section"
            ),
        );
        partial(out, biodata::text!("/result/label"));
        return;
    };
    if found
        .iter()
        .any(|(_, header)| header.id.to_string() == chosen)
    {
        // The label carries the heading; what it lacks is the asked subsection.
        return;
    }
    if found.is_empty() {
        note(
            out,
            &format!("none of the {total} labels under this name carries a {heading} section"),
        );
        return;
    }
    if !prefix {
        label_choice::generic_name(&mut found);
    }
    label_choice::unmark(&mut found);
    found.sort_by(|a, b| a.0.cmp(&b.0));
    let mut seen = std::collections::BTreeSet::new();
    found.retain(|(_, header)| seen.insert(header.id.to_string()));
    let offered = found.len().min(OFFERED);
    let verb = if found.len() == 1 { "carries" } else { "carry" };
    note(
        out,
        &format!(
            "{} of the {total} labels under this name {verb} a {heading} section; next reads the first {offered} of them",
            found.len()
        ),
    );
    for (_, header) in found.iter().take(OFFERED) {
        if let Some(get) = crate::next::checked(
            query.with_native_id(header.id.clone()),
            Source::OpenfdaLabel,
            &mut out.problems,
        ) {
            out.next.push(crate::next::Step::run(
                StepKind::Disambiguate,
                &[Source::OpenfdaLabel],
                Request::GetDrug(get),
                cx.fresh,
            ));
        }
    }
    partial(out, biodata::text!("/result/label"));
}

/// The labels under the name, matched as the lookup matched them, that carry the heading;
/// none when the search failed or refused a label.
fn carriers(
    cx: &Ctx<'_>,
    query: &DrugGet,
    heading: &str,
    prefix: bool,
    out: &mut Outcome,
) -> Option<Vec<(Rank, DrugHeader)>> {
    let command = cx.fetch.command_deadline(cx.budget);
    let leg = cx
        .fetch
        .leg(&source::SPEC, command.deadline())
        .fresh(cx.fresh);
    let input = query.input();
    let mut found = Vec::new();
    let read = source::search_names_carrying(&leg, input, heading).and_then(|pages| {
        let mut whole = true;
        for page in pages {
            whole &= page.window.refusals() == Refusal::None;
            for row in &page.window.rows {
                found.push(match row.exact_name_match(input) {
                    Some(matched) if !prefix => label_choice::candidate(matched, row)?,
                    None if prefix && row.brand_prefix(input) => {
                        label_choice::prefix_candidate(row)?
                    }
                    _ => continue,
                });
            }
        }
        Ok(whole)
    });
    let remaining = leg.command_remaining();
    let error = match &read {
        Err(NamePageError::Request(error)) => Some(*error),
        _ => None,
    };
    let attempt = status::source(Source::OpenfdaLabel, leg.finish(), error);
    command.finish(remaining);
    if let Some(source) = out
        .sources
        .iter_mut()
        .find(|s| s.source == Source::OpenfdaLabel)
    {
        for notice in attempt.notices {
            if !source.notices.contains(&notice) {
                source.notices.push(notice);
            }
        }
    }
    matches!(read, Ok(true)).then_some(found)
}

/// Add a sentence to the label read's hint.
fn note(out: &mut Outcome, sentence: &str) {
    let ReplyData::DrugLabel {
        body: Some(body), ..
    } = &mut out.body
    else {
        return;
    };
    let hint = match &body.hint {
        Some(hint) => format!("{hint}; {sentence}"),
        None => sentence.to_owned(),
    };
    // A sentence that cannot form reply text leaves the hint as it was; the status and the
    // next reads already carry the finding.
    body.hint = match hint.parse() {
        Ok(hint) => Some(hint),
        Err(_) => body.hint.take(),
    };
}
