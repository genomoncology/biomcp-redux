//! The names of the drugs asked with `--drug-stages`: the caller's, and those that the NCI Thesaurus
//! gives the same drug.
use crate::{Ctx, Outcome, status};
use biomcp_adapters::{
    ctgov::{DrugInput, NciNames, combined_parts},
    ncit::{DrugName, Families},
};
use biomcp_fetch::Deadline;
use biomcp_types::{Source, TrialSearch};
use std::{collections::BTreeSet, time::Duration};

/// What the trial search keeps of the command's time: 15 s for its pages, and the registry's
/// version.
const TRIALS: Duration = Duration::from_secs(17);

/// The asked drugs, and whether their names were left unread.
pub(super) struct PreparedDrugs {
    pub inputs: Vec<DrugInput>,
    pub lookup_failed: bool,
}

/// Read each entry (`name|other name`), and ask NCI and ChEMBL for more names unless the term is
/// exact.
pub(super) fn prepare<'a>(
    cx: &Ctx<'a>,
    query: &TrialSearch,
    out: &mut Outcome,
    deadline: &mut Deadline<'a>,
) -> PreparedDrugs {
    let asked: Vec<_> = query.drug_stages().iter().map(names).collect();
    let as_asked = |nci: NciNames| {
        let input = |names: &Vec<_>| DrugInput {
            names: names.clone(),
            nci: nci.clone(),
            apart: Vec::new(),
            parts: Vec::new(),
        };
        asked.iter().map(input).collect()
    };
    let inputs = if query.exact_term() || cx.fetch.disabled(query.source().source()) {
        Some(as_asked(NciNames::NotAsked))
    } else {
        lookup(cx, &asked, out, deadline)
    };
    PreparedDrugs {
        lookup_failed: inputs.is_none(),
        inputs: inputs.unwrap_or_else(|| as_asked(NciNames::Unread)),
    }
}

fn names(entry: &biodata::Text) -> Vec<Box<str>> {
    let mut seen = BTreeSet::new();
    let parts = entry.as_str().split('|').map(str::trim);
    parts
        .filter(|part| !part.is_empty() && seen.insert(part.to_lowercase()))
        .map(Into::into)
        .collect()
}

/// The names of every drug; nothing if NCI is off or fails, which the reply then says.
#[expect(
    clippy::disallowed_methods,
    reason = "Times nested commands, which charge their own command clocks; it opens no leg (1038)"
)]
fn lookup<'a>(
    cx: &Ctx<'a>,
    asked: &[Vec<Box<str>>],
    out: &mut Outcome,
    deadline: &mut Deadline<'a>,
) -> Option<Vec<DrugInput>> {
    let left = deadline.remaining();
    let share = left.saturating_sub(TRIALS).max(left * 2 / 5);
    let stage = cx.fetch.deadline(share);
    let started = stage.remaining();
    let all: Vec<_> = asked.iter().flatten().map(AsRef::as_ref).collect();
    let cx = &cx.within(share);
    let families = cx.read_families(&all);
    let source = cx.forms.take_row(Source::Ncit);
    let found = families.map(|families| {
        cx.read_forms(&families.drugs().chain(all).collect::<Vec<_>>());
        asked
            .iter()
            .map(|names| input(cx, &families, names))
            .collect()
    });
    *deadline = deadline.after_stage(started.saturating_sub(stage.remaining()));
    let mut source = source?;
    if found.is_none() {
        let reason = source.reason;
        source.guide(
            "NCI Thesaurus did not answer for the drugs' other names; trials listed only \
             under those may be missing.",
        );
        let at = format!("/sources/{}", out.sources.len()).parse();
        let at = at.unwrap_or_else(|_| biodata::text!("/sources"));
        status::missing(out, at, Source::Ncit, reason);
    }
    out.sources.push(source);
    found
}

/// One drug with the names of its salts and esters, and those that only one source links to it.
fn input(cx: &Ctx<'_>, families: &Families, names: &[Box<str>]) -> DrugInput {
    let same = |form: &str, base: &str| cx.stated_same(form, base);
    let (nci, apart) = match families.names(names, &same) {
        Some((mut found, mut apart)) => {
            let given = |drug: &&str| found.iter().any(|name| name.name.as_ref() == *drug);
            let own = families.drugs().filter(given);
            let own = own.chain(names.iter().map(AsRef::as_ref));
            let forms: Vec<_> = own.map(|name| cx.named_forms(name)).collect();
            let (same, offered): (Vec<_>, Vec<_>) = forms.into_iter().unzip();
            for form in offered.into_iter().flatten() {
                if !apart.iter().any(|name| name.eq_ignore_ascii_case(&form)) {
                    apart.push(form.into());
                }
            }
            for form in same.into_iter().flatten() {
                if !found
                    .iter()
                    .any(|name| name.name.eq_ignore_ascii_case(&form))
                {
                    found.push(DrugName::form(&form));
                }
            }
            (NciNames::Found(found), apart)
        }
        None => (NciNames::NoEntry, Vec::new()),
    };
    let mut all = names.to_vec();
    if let NciNames::Found(found) = &nci {
        all.extend(found.iter().map(|name| name.name.clone()));
    }
    let parts = combined_parts(&all).into_iter().map(|part| {
        let base = cx.base_drug(&part).unwrap_or_else(|| part.to_string());
        let (forms, _) = cx.named_forms(&base);
        (part, std::iter::once(base).chain(forms).collect())
    });
    DrugInput {
        parts: parts.collect(),
        names: names.to_vec(),
        nci,
        apart,
    }
}
