//! Choose one label when several share a drug name, and say which and why.
use super::resolve::{Rank, within};
use crate::{Ctx, Outcome, status};
use biodata::{DrugId, Text};
use biomcp_adapters::openfda_label::{self as source, LabelHolder, Record};
use biomcp_fetch::{Deadline, Leg, RequestError};
use biomcp_types::{DrugGet, DrugHeader, DrugNameMatch, DrugSource, SourceNotice};
use std::cmp::Reverse;

/// The label ordering a name get applies, stated in every label name lookup.
pub(super) const RANKING: &str = "exact brands before generics unless any match uses the name as generic; \
     then brand-name NDA/BLA, other NDA/BLA, other labels; original packager first; \
     most numbered indications; newest revision";

/// Brand match first, then the label holder, then the original packager's label before a
/// repackager's copy, then more numbered indications; the source's newest-first order breaks
/// ties. A label whose generic name matches ranks as generic even when its brand name matches
/// too; `generic_name` then settles every label's match.
pub(super) fn rank(matched: DrugNameMatch, row: &Record) -> Rank {
    let choice = row.choice();
    (
        u8::from(matched != DrugNameMatch::Brand),
        choice.holder as u8,
        u8::from(!choice.original),
        Reverse(choice.indications),
        String::new(),
    )
}

/// The name rank of a label found only because its brand name begins with the name, as
/// WELLBUTRIN XL begins with Wellbutrin; used only when no label carries the name whole.
pub(super) const PREFIX: u8 = 2;

/// Rank a brand-prefix label by the same tiers as a whole-name match.
pub(super) fn prefix_rank(row: &Record) -> Rank {
    let (_, holder, copy, indications, key) = rank(DrugNameMatch::Brand, row);
    (PREFIX, holder, copy, indications, key)
}

/// When some matching label carries the name as its generic name, the name is a generic name,
/// so a label whose brand name repeats it (a generic maker filing as "Metformin") is no exact
/// brand match, and every label is ranked by the tiers alone.
pub(super) fn generic_name(candidates: &mut [(Rank, DrugHeader)]) {
    if candidates.iter().any(|((matched, ..), _)| *matched == 1) {
        for ((matched, ..), _) in candidates {
            *matched = 1;
        }
    }
}

/// Whether the labels were found by brand prefix, and the distinct brand names they carry.
pub(super) fn prefixed(candidates: &[(Rank, DrugHeader)]) -> Option<Vec<String>> {
    let ((matched, ..), _) = candidates.first()?;
    if *matched != PREFIX {
        return None;
    }
    let mut names: Vec<String> = Vec::new();
    for (_, header) in candidates {
        if let Some(name) = header.name.as_ref().map(|n| n.as_str().to_uppercase())
            && !names.contains(&name)
        {
            names.push(name);
        }
    }
    Some(names)
}

fn kind(holder: u8) -> &'static str {
    if holder == LabelHolder::Brand as u8 {
        "a brand-name NDA/BLA label"
    } else if holder == LabelHolder::Application as u8 {
        "an NDA/BLA label under the generic name"
    } else {
        "a generic or other label"
    }
}

/// Which label was chosen and why, with how many others of each kind share the name; none
/// when only one label matched.
pub(super) fn reason(candidates: &[(Rank, DrugHeader)]) -> Option<Box<str>> {
    let chosen = reason_among(candidates);
    let Some(names) = prefixed(candidates) else {
        return chosen;
    };
    let found = format!(
        "no label carries this name as a whole brand or generic name; {} {} a brand name that \
         begins with it: {}",
        candidates.len(),
        if candidates.len() == 1 {
            "label carries"
        } else {
            "labels carry"
        },
        named(&names)
    );
    Some(
        match chosen {
            Some(chosen) => format!("{found}; {chosen}"),
            None => found,
        }
        .into(),
    )
}

/// How many brand names a prefix match lists; a store brand or a word such as "Vicks" begins
/// hundreds of brand names, and the reply keeps its byte ceiling.
const NAMED: usize = 10;

/// The first brand names, and how many more there are.
fn named(names: &[String]) -> String {
    match names.len().checked_sub(NAMED) {
        Some(more) if more > 0 => format!("{}, and {more} more", names[..NAMED].join(", ")),
        _ => names.join(", "),
    }
}

fn reason_among(candidates: &[(Rank, DrugHeader)]) -> Option<Box<str>> {
    let (((_, holder, copy, Reverse(numbered), _), chosen), others) = candidates.split_first()?;
    if others.is_empty() {
        return None;
    }
    let packager = if *copy == 0 {
        " from its original packager"
    } else {
        " repackaged by another firm"
    };
    let copies = others
        .iter()
        .filter(|((_, _, copy, _, _), _)| *copy != 0)
        .count();
    let listing = if *numbered > 0 {
        format!(" listing {numbered} numbered indications")
    } else {
        String::new()
    };
    let counts: Vec<String> = [
        LabelHolder::Brand,
        LabelHolder::Application,
        LabelHolder::Other,
    ]
    .into_iter()
    .filter_map(|each| {
        let n = others
            .iter()
            .filter(|((_, holder, _, _, _), _)| *holder == each as u8)
            .count();
        let plural = kind(each as u8)
            .split_once(' ')
            .map_or("", |(_, rest)| rest)
            .replace("label", "labels");
        (n > 0).then(|| format!("{n} {plural}"))
    })
    .collect();
    let (s, verb) = if others.len() == 1 {
        ("", "s")
    } else {
        ("s", "")
    };
    let copies = match copies {
        0 => String::new(),
        1 => "; 1 is a repackaged copy".into(),
        n => format!("; {n} are repackaged copies"),
    };
    Some(
        format!(
            "chose {} ({}), {}{packager}{listing}; {} other label{s} share{verb} this name: {}{copies}",
            chosen.name.as_ref().map_or("", |n| n.as_str()),
            chosen.id,
            kind(*holder),
            others.len(),
            counts.join(", "),
        )
        .into(),
    )
}

/// A brand found only on repackager copies can use the original packager's label from the
/// same application. Multiple possible applications give no basis for recovering one holder.
pub(super) fn recover(
    cx: &Ctx<'_>,
    deadline: &Deadline<'_>,
    queries: &[DrugGet],
    candidates: &mut Vec<(Rank, DrugHeader)>,
    discovery: &mut Outcome,
) -> Option<Vec<Outcome>> {
    let application = repackaged_application(candidates).cloned()?;
    let mut holders = find_holders(&within(cx, deadline.remaining()), &application, discovery);
    holders.sort_by(|a, b| a.0.cmp(&b.0));
    let read = holders.first().and_then(|(_, holder)| {
        crate::next::checked(
            super::selected_as(&within(cx, deadline.remaining()), queries, &holder.id, true),
            DrugSource::OpenfdaLabel.source(),
            &mut discovery.problems,
        )
    });
    if let Some(read) = read.filter(|parts| {
        parts
            .iter()
            .all(|out| super::label_application::verified_label(out, application.as_str()))
    }) {
        holders.append(candidates);
        *candidates = holders;
        disclose(
            discovery,
            format!(
                "The brand search found repackaged copies; checked application {application} for the original packager's label."
            ),
        );
        return Some(read);
    }
    disclose(
        discovery,
        format!(
            "The holder label for {application} could not be read. The fallback label is a repackager's copy."
        ),
    );
    disclose(
        discovery,
        format!(
            "For FDA approval documents, use get drug {application} approvals --source drugsfda."
        ),
    );
    None
}

fn find_holders(
    cx: &Ctx<'_>,
    application: &Text,
    discovery: &mut Outcome,
) -> Vec<(Rank, DrugHeader)> {
    let command = cx.fetch.command_deadline(cx.budget);
    let leg = cx
        .fetch
        .leg(&source::SPEC, command.deadline())
        .fresh(cx.fresh);
    let found = original_packagers(&leg, application, &mut discovery.problems);
    let remaining = leg.command_remaining();
    let error = found.as_ref().err().copied();
    let attempt = status::source(DrugSource::OpenfdaLabel.source(), leg.finish(), error);
    command.finish(remaining);
    if let Some(source) = discovery.sources.first_mut() {
        source.notices.extend(attempt.notices);
    }
    match found {
        Ok(found) => found,
        Err(error) => {
            disclose(
                discovery,
                format!(
                    "Could not check application {application} for the original packager: {error}."
                ),
            );
            Vec::new()
        }
    }
}

fn disclose(discovery: &mut Outcome, message: String) {
    if let Some(source) = discovery.sources.first_mut() {
        source.notices.push(SourceNotice::RequestGuidance {
            data_date: None,
            message: message.into(),
            retry_after_seconds: None,
        });
    }
}

fn repackaged_application(candidates: &[(Rank, DrugHeader)]) -> Option<&Text> {
    let [application] = candidates.first()?.1.application_numbers.as_ref() else {
        return None;
    };
    if !application
        .as_str()
        .parse::<DrugId>()
        .is_ok_and(|id| DrugSource::Drugsfda.accepts(&id))
    {
        return None;
    }
    candidates
        .iter()
        .all(|((matched, tier, copy, ..), header)| {
            (*matched, *tier, *copy) == (0, LabelHolder::Brand as u8, 1)
                && header.application_numbers.as_ref() == std::slice::from_ref(application)
        })
        .then_some(application)
}

fn original_packagers(
    leg: &Leg<'_>,
    application: &Text,
    problems: &mut Vec<biomcp_types::Problem>,
) -> Result<Vec<(Rank, DrugHeader)>, RequestError> {
    let mut offset = 0;
    let mut originals = Vec::new();
    loop {
        let page = source::search(leg, application, 50, offset).page?;
        problems.extend(page.problems);
        for row in &page.window.rows {
            if row.choice().original {
                let header = row.header()?;
                if header.application_numbers.contains(application) {
                    // The input matched the brand on the copies; the application links the
                    // original, whose own published name may be generic.
                    originals.push((rank(DrugNameMatch::Brand, row), header));
                }
            }
        }
        let Some(next) = page.window.next_offset() else {
            return Ok(originals);
        };
        offset = next;
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn prefix_reason_names_at_most_ten_brands() {
        let names: Vec<String> = (1..=143).map(|n| format!("VICKS {n}")).collect();
        let listed = super::named(&names);
        assert!(listed.ends_with("VICKS 10, and 133 more"), "{listed}");
        let few: Vec<String> = names[..10].to_vec();
        assert_eq!(super::named(&few), few.join(", "));
    }
}
