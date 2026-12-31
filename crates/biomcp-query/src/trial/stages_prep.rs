//! The names of the drugs asked with `--drug-stages`: the caller's, and those that the NCI Thesaurus
//! gives the same drug.
use crate::{Ctx, Outcome, status};
use biomcp_adapters::ctgov::{DrugInput, NciNames};
use biomcp_fetch::Deadline;
use biomcp_types::{Reason, Source, SourceStatus, TrialSearch};
use std::{collections::BTreeSet, time::Duration};

/// What the trial search keeps of the command's time: 15 s for its pages, and the registry's
/// version.
const TRIALS: Duration = Duration::from_secs(17);

/// The asked drugs, and whether their names were left unread.
pub(super) struct PreparedDrugs {
    pub inputs: Vec<DrugInput>,
    pub lookup_failed: bool,
}

/// Read each entry (`name|other name`), and ask NCI for more names unless the term is exact.
pub(super) fn prepare<'a>(
    cx: &Ctx<'a>,
    query: &TrialSearch,
    out: &mut Outcome,
    deadline: &mut Deadline<'a>,
) -> PreparedDrugs {
    let asked: Vec<_> = query.drug_stages().iter().map(names).collect();
    let nci = if query.exact_term() || cx.fetch.disabled(query.source().source()) {
        vec![NciNames::NotAsked; asked.len()]
    } else {
        lookup(cx, &asked, out, deadline).unwrap_or_else(|| vec![NciNames::Unread; asked.len()])
    };
    PreparedDrugs {
        lookup_failed: nci.iter().any(|names| matches!(names, NciNames::Unread)),
        inputs: asked
            .into_iter()
            .zip(nci)
            .map(|(names, nci)| DrugInput { names, nci })
            .collect(),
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

/// NCI's names of every drug; nothing if NCI is off or fails, which the reply then says.
fn lookup<'a>(
    cx: &Ctx<'a>,
    asked: &[Vec<Box<str>>],
    out: &mut Outcome,
    deadline: &mut Deadline<'a>,
) -> Option<Vec<NciNames>> {
    let left = deadline.remaining();
    let share = left.saturating_sub(TRIALS).max(left * 2 / 5);
    let leg = cx
        .fetch
        .leg(&biomcp_adapters::ncit::SPEC, deadline.child(share))
        .fresh(cx.fresh);
    let started = leg.remaining();
    let result = biomcp_adapters::ncit::drug_names_batch(&leg, asked);
    *deadline = deadline.after_stage(started.saturating_sub(leg.remaining()));
    let error = result.as_ref().err().copied();
    let mut source = status::source(Source::Ncit, leg.finish(), error);
    match result {
        Ok(found) => {
            out.sources.push(source);
            let names = |names: Option<_>| names.map_or(NciNames::NoEntry, NciNames::Found);
            Some(found.into_iter().map(names).collect())
        }
        Err(error) => {
            let reason = status::reason(error);
            if reason != Some(Reason::Disabled) {
                source.set_status(SourceStatus::Skipped(reason));
            }
            source.guide(
                "NCI Thesaurus did not answer for the drugs' other names; trials listed only \
                 under those may be missing.",
            );
            let at = format!("/sources/{}", out.sources.len()).parse();
            let at = at.unwrap_or_else(|_| biodata::text!("/sources"));
            out.sources.push(source);
            status::missing(out, at, Source::Ncit, reason);
            None
        }
    }
}
