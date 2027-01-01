//! A change decides which gene a doubtful name means: TSC-1 is CCL26 in HGNC, and only TSC1 has
//! R692* (1746).
use crate::{Ctx, Outcome, next::Step, status};
use biodata::GeneSymbol;
use biomcp_adapters::clinvar::Statement;
use biomcp_fetch::Deadline;
use biomcp_types::{
    ReplyData, Request, Source, SourceNotice, SourceOutcome, SourceState, Status, StepKind,
    VariantCard, VariantGet, VariantResolution,
};

/// The sources that say which other genes a name may mean.
const NAMES: [Source; 2] = [Source::UniProt, Source::Ncit];

/// When the gene that the name was read as does not have the change, look for it in the other
/// genes that the name may mean, and in those that only share its letters, as ABCC1 does for
/// MRP-1. The only one that has it is the answer. A gene has a change only when a record states it.
pub(super) fn settle<'a>(
    cx: &Ctx<'a>,
    query: &VariantGet,
    mut out: Outcome,
    deadline: &mut Deadline<'a>,
) -> Outcome {
    let asked = |genes: Vec<GeneSymbol>| -> Vec<_> {
        let genes = genes.into_iter();
        genes
            .filter_map(|gene| Some((query.with_shorthand_gene(&gene)?, gene)))
            .collect()
    };
    let named = asked(std::mem::take(&mut out.other_genes));
    if out.stated == Statement::Change {
        offer(cx, &named, &mut out);
        return out;
    }
    let mut others = named.clone();
    others.extend(asked(std::mem::take(&mut out.same_letters)));
    if others.is_empty() {
        return out;
    }
    let mut looked: Vec<_> = others
        .iter()
        .map(|(asked, gene)| (gene.as_str(), super::read(cx, asked, deadline)))
        .collect();
    let holds = |read: &Outcome| read.stated == Statement::Change;
    let hits = looked.iter().filter(|(_, read)| holds(read)).count();
    // A lookup that failed may have missed the change, and a source that was not read for the name
    // another gene.
    let unread = unread(&out);
    let reads = looked.iter().map(|(_, read)| read);
    let whole = reads.chain([&out]).all(|read| {
        let failed =
            |row: &SourceOutcome| matches!(row.state, SourceState::Failed | SourceState::Stale);
        !read.sources.iter().any(failed)
    }) && unread.is_none()
        && !(out.incomplete.iter()).any(|gap| NAMES.contains(&gap.source));
    if hits == 1
        && let Some(at) = looked.iter().position(|(_, read)| holds(read))
    {
        let (gene, hit) = looked.swap_remove(at);
        let listed = named.iter().any(|(_, other)| other.as_str() == gene);
        let said = only(gene, listed, whole, unread);
        let mut found = answer(query, hit, out, said);
        if !whole && found.status() == Status::Complete {
            unsettled(&mut found);
        }
        return found;
    }
    let names: Vec<_> = looked.iter().map(|(gene, _)| *gene).collect();
    let partly = looked
        .iter()
        .any(|(_, read)| read.stated == Statement::Part);
    for (_, read) in looked {
        add_sources(&mut out, read);
    }
    if hits == 0 && whole && !partly {
        let names = names.join(", ");
        say(
            &mut out,
            format!("The change was looked up in {names} too and is in none of these genes."),
        );
        offer(cx, &named, &mut out);
        // What ClinVar's text finds for the first gene is shown as it is for any gene.
        if card(&mut out).is_some_and(|card| !card.candidates.is_empty()) {
            return out;
        }
        out.incomplete.clear();
        resolve(&mut out, VariantResolution::Absent);
        status::item(&mut out, false, false, false);
        return out;
    }
    offer(cx, &others, &mut out);
    resolve(&mut out, VariantResolution::Candidates);
    unsettled(&mut out);
    out
}

/// Say that one gene alone has the change; `listed` when a source gives it the name itself.
fn only(gene: &str, listed: bool, whole: bool, unread: Option<&str>) -> String {
    if whole && !listed {
        format!(
            "Only {gene}, which HGNC gives a name with the same letters, has the change, so \
             this answer is for {gene}."
        )
    } else if whole {
        format!("Only {gene} has the change, so this answer is for {gene}.")
    } else if let Some(source) = unread {
        format!(
            "{gene} has the change, so this answer is for {gene}, but {source} was not read \
             for the name."
        )
    } else {
        format!(
            "{gene} has the change, so this answer is for {gene}, but not every source was \
             read for the name and its other genes."
        )
    }
}

/// Add the sources of a lookup that is not the answer. What they say of reading one gene alone
/// does not hold for the name.
fn add_sources(out: &mut Outcome, mut read: Outcome) {
    for row in &mut read.sources {
        if matches!(row.source, Source::Hgnc | Source::ClinVar) {
            let said =
                |notice: &SourceNotice| matches!(notice, SourceNotice::RequestGuidance { .. });
            row.notices.retain(|notice| !said(notice));
        }
    }
    super::shorthand::merge_sources(&mut out.sources, read.sources);
    out.local = out.local.or(read.local);
}

/// The source that was asked for the name and could not say, switched off or failed.
fn unread(out: &Outcome) -> Option<&'static str> {
    let asked = |row: &&SourceOutcome| NAMES.contains(&row.source) && row.state != SourceState::Ok;
    out.sources.iter().find(asked).map(|row| match row.source {
        Source::UniProt => "UniProt",
        _ => "the NCI Thesaurus",
    })
}

fn unsettled(out: &mut Outcome) {
    status::item(out, true, false, true);
    let at = biodata::text!("/result/resolution");
    status::missing(out, at, Source::Hgnc, None);
}

/// The card of the one gene that has the change, under the query as typed, with the rows of the
/// sources that were asked for the name.
fn answer(query: &VariantGet, mut found: Outcome, first: Outcome, said: String) -> Outcome {
    let hgnc = |row: &&SourceOutcome| row.source == Source::Hgnc;
    let facts = first.sources.iter().find(hgnc).and_then(|row| {
        let SourceNotice::RequestGuidance { message, .. } = row.notices.first()? else {
            return None;
        };
        let (facts, _) = message
            .split_once(". ")
            .or_else(|| message.split_once("; this answer"))?;
        Some(facts.to_owned())
    });
    for row in &mut found.sources {
        if row.source == Source::Hgnc {
            row.notices.clear();
        }
    }
    let rows = first.sources.into_iter();
    found
        .sources
        .extend(rows.filter(|row| NAMES.contains(&row.source)));
    say(
        &mut found,
        facts.map_or(said.clone(), |facts| format!("{facts}. {said}")),
    );
    if found.status() == Status::Complete {
        status::item(&mut found, true, false, false);
    }
    if let ReplyData::VariantCard {
        body: Some(card), ..
    } = found.body
    {
        found.body = super::reply(query, card, &found.sources, None);
    }
    found
}

fn say(out: &mut Outcome, message: String) {
    if let Some(row) = out.sources.iter_mut().find(|s| s.source == Source::Hgnc) {
        row.guide(message);
    }
}

fn offer(cx: &Ctx<'_>, others: &[(VariantGet, GeneSymbol)], out: &mut Outcome) {
    for (asked, _) in others {
        let step = Step::run(
            StepKind::Disambiguate,
            &super::next_sources(cx.fetch, asked),
            Request::GetVariant(asked.clone()),
            false,
        );
        let seen = |known: &Step| known.1 == step.1;
        if !out.next.iter().any(seen) {
            out.next.push(step);
        }
    }
}

fn card(out: &mut Outcome) -> Option<&mut VariantCard> {
    match &mut out.body {
        ReplyData::VariantCard { body, .. } => body.as_mut(),
        _ => None,
    }
}

fn resolve(out: &mut Outcome, resolution: VariantResolution) {
    if let Some(card) = card(out) {
        card.resolution = resolution;
    }
}
