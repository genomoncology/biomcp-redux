//! Drugs from the NCI Thesaurus: the ones that carry a name, or all that NCI ties to a target.
use crate::{
    Ctx, Outcome,
    gene::{GeneName, NamedGene, gene_name},
    next::Step,
    sized_page::characters,
    status,
};
use biodata::{GeneSymbol, Text};
use biomcp_adapters::ncit::{self, Listed};
use biomcp_fetch::Deadline;
use biomcp_types::{
    DrugNcitPage, DrugSearch, NcitDrug, NcitDrugs, ProteinGet, ProteinInput, ReplyBody, ReplyData,
    Request, Source, SourceOutcome, StepKind, TrialSearch, UsageError,
};

const ATTRIBUTION: &str = "NCI Thesaurus, National Cancer Institute, CC BY 4.0; target: NCI's \
    target field; class: only a class of drugs against the target, no statement that this \
    drug acts on it";

pub(crate) fn search(cx: &Ctx<'_>, query: &DrugSearch) -> Outcome {
    let mut out = status::empty(DrugNcitPage::into_reply(query.clone(), None));
    let command = cx.fetch.source_command_deadline(&ncit::SPEC, cx.budget);
    let mut deadline = command.deadline();
    let named = query
        .target()
        .and_then(|target| gene(cx, target, &mut deadline, &mut out));
    let leg = cx.fetch.leg(&ncit::SPEC, deadline).fresh(cx.fresh);
    let result = match (query.target(), query.query()) {
        (Some(target), _) => {
            let gene = match named.as_ref().map(|named| &named.name) {
                Some(GeneName::One(gene)) => Some(gene.as_ref()),
                _ => None,
            };
            ncit::drugs_of(&leg, target.as_str(), gene)
        }
        (None, Some(name)) => ncit::drug_named(&leg, name.as_str()),
        (None, None) => return super::unsupported(query.source(), out),
    };
    let error = match &result {
        Ok(listed) => listed.unread,
        Err(error) => Some(*error),
    };
    out.local = error.and_then(status::local);
    let mut source = status::source(Source::Ncit, leg.finish(), error);
    let mut as_typed = false;
    let mut stages = None;
    match result {
        Ok(listed) => {
            // A list with a part missing is still what NCI answered.
            let missing = listed.unread_rows > 0;
            as_typed = listed.as_typed && !listed.rows.is_empty();
            stages = answer(cx, query, listed, source, &mut out);
            status::item(&mut out, true, false, missing);
        }
        Err(_) => {
            source.guide(
                "The NCI Thesaurus didn't answer, so this doesn't say that it has no such drug.",
            );
            out.sources.push(source);
            status::search(&mut out);
        }
    }
    if let Some(target) = query.target() {
        let protein = match named.as_ref().map(|named| &named.name) {
            Some(GeneName::One(gene)) => Some(ProteinInput::Gene(gene.symbol.clone())),
            _ => ProteinInput::accession(target.as_str()),
        };
        if let Some(named) = named
            && !matches!(out.body, ReplyData::Usage(_))
        {
            settle(named, as_typed, target, &mut out, |_, gene| {
                Step::run(
                    StepKind::Disambiguate,
                    &[Source::Ncit],
                    Request::SearchDrug(query.with_target(gene)),
                    cx.fresh,
                )
            });
        }
        elsewhere(cx, target, protein, &mut out);
        out.next.extend(stages);
    }
    command.finish(deadline.remaining());
    out
}

/// The gene that the target names, by the rule for every command that takes a gene.
fn gene<'a>(
    cx: &Ctx<'a>,
    target: &Text,
    deadline: &mut Deadline<'a>,
    out: &mut Outcome,
) -> Option<NamedGene> {
    // Words such as "KRAS G12D" are no gene's name; NCI is asked for them as typed.
    match target.as_str().parse::<GeneSymbol>() {
        Ok(symbol) => Some(gene_name(cx, &symbol, deadline, &mut out.problems)),
        Err(_) => None,
    }
}

/// Add how the target's name was read. Where NCI has a target of its own under the typed name,
/// that is the answer, whichever genes carry the name too.
fn settle(
    mut named: NamedGene,
    as_typed: bool,
    target: &Text,
    out: &mut Outcome,
    offer: impl Fn(&GeneSymbol, Text) -> Step,
) {
    // NCI's row for the drugs speaks for a lookup of the name that has nothing to say.
    named.synonyms.retain(|row| {
        let said = !row.notices.is_empty() || row.state != biomcp_types::SourceState::Ok;
        row.source != Source::Ncit || said
    });
    if !as_typed || matches!(named.name, GeneName::Failed) {
        let at = biodata::text!("/query/target");
        return named.settle(out, at, crate::gene::found, offer);
    }
    if let (GeneName::One(gene), Some(row)) = (&named.name, &mut named.source) {
        row.notices.clear();
        row.guide(format!(
            "NCI has {target} as a target of its own, so this answer is for {target} and not for \
             the gene {} alone.",
            gene.symbol
        ));
    }
    let rows = named.source.into_iter().chain(named.synonyms);
    out.sources.splice(..0, rows);
}

fn answer(
    cx: &Ctx<'_>,
    query: &DrugSearch,
    listed: Listed,
    mut source: SourceOutcome,
    out: &mut Outcome,
) -> Option<Step> {
    let mut stages = None;
    let total = listed.rows.len() as u64;
    source.count = Some(total);
    if let Some(guide) = guide(query, &listed) {
        source.guide(guide);
    }
    let left_out = left_out(&listed);
    let mut drugs = NcitDrugs {
        page: String::new(),
        version: listed.version,
        targets: listed.targets.into(),
        left_out,
        items: Box::default(),
    };
    if query.target().is_none() {
        drugs.items = super::fda_list::page(cx, query, listed.rows.into_iter(), out);
        let page = out.page.as_ref();
        let (from, returned) = page.map_or((0, 0), |page| (page.offset, page.returned));
        drugs.page = match (total, from) {
            (0, _) => "no drug with this name".into(),
            (_, 0) => format!("{returned} of {total} drugs"),
            _ => format!("drugs {} to {} of {total}", from + 1, from + returned),
        };
        source.retrieved_count = Some(returned);
        out.sources.push(source);
    } else {
        let first = query.at_token(None);
        let frame = characters(&source)
            + characters(&drugs)
            + 2 * characters(&first)
            + stages_room(&listed.rows);
        let Some(page) = crate::sized_page::cut(
            listed.rows,
            |row: &NcitDrug| Some(row.id.as_str()),
            (frame, "no drug with this target"),
            (query.drug_list_limit(), query.next_page()),
            (Source::Ncit, &mut out.problems),
        ) else {
            out.body = ReplyData::Usage(UsageError::DrugListChanged);
            let first = Request::SearchDrug(first);
            out.next
                .push(Step::run(StepKind::Configure, &[Source::Ncit], first, true));
            return None;
        };
        if !cx.fetch.disabled(Source::ClinicalTrialsGov)
            && let Some((names, message)) = stages_call(&page.rows)
            && let Some(names) = crate::next::checked(
                names.iter().map(|name| Text::new(name)).collect(),
                Source::Ncit,
                &mut out.problems,
            )
        {
            source.guide(message);
            stages = Some(Step::run(
                StepKind::Pivot,
                &[Source::ClinicalTrialsGov],
                Request::SearchTrial(TrialSearch::stages_of(names)),
                cx.fresh,
            ));
        }
        drugs.items = page.rows;
        drugs.page = page.place;
        source.retrieved_count = Some(page.info.returned);
        out.page = Some(page.info);
        out.sources.push(source);
        if let Some(token) = page.next {
            let next = Request::SearchDrug(query.at_token(Some(token)));
            out.next
                .push(Step::run(StepKind::Page, &[Source::Ncit], next, false));
        }
    }
    out.body = DrugNcitPage {
        drugs,
        attribution: ATTRIBUTION.into(),
    }
    .with_query(query.clone());
    stages
}

/// The page's first drugs by the names that trials use, as many as one call takes, and what the
/// call with them says. Nothing when NCI only describes the page's drugs.
pub(super) fn stages_call(rows: &[NcitDrug]) -> Option<(Box<[&str]>, String)> {
    let mut names = rows.iter().filter_map(ncit::trial_name);
    let first: Box<[_]> = names.by_ref().take(TrialSearch::MAX_DRUG_STAGES).collect();
    let most = TrialSearch::MAX_DRUG_STAGES;
    let says = match (first.len(), names.next()) {
        (0, _) => return None,
        (_, Some(_)) => format!(
            "the first {most} drugs here are in trials. For all of them, use --limit {most}: each \
             page then has its own call."
        ),
        (_, None) => format!("the drugs here are in trials; one call takes up to {most}."),
    };
    let described = if rows.iter().any(|row| ncit::trial_name(row).is_none()) {
        " The call leaves out drugs that NCI only describes."
    } else {
        ""
    };
    let message = format!("The call with --drug-stages says how far {says}{described}");
    Some((first, message))
}

/// Characters that `stages_call` adds to a page, at most: the longest names of the whole list
/// stand for those of any page.
fn stages_room(rows: &[NcitDrug]) -> usize {
    const CALL_AND_MESSAGE: usize = 350;
    let names = rows.iter().filter_map(ncit::trial_name);
    let mut lengths: Vec<_> = names.map(|name| characters(&name) + 1).collect();
    lengths.sort_unstable_by(|one, other| other.cmp(one));
    match lengths.len() {
        0 => 0,
        _ => {
            CALL_AND_MESSAGE
                + lengths
                    .iter()
                    .take(TrialSearch::MAX_DRUG_STAGES)
                    .sum::<usize>()
        }
    }
}

/// What an empty or a short list means.
fn guide(query: &DrugSearch, listed: &Listed) -> Option<String> {
    let missing = listed.unread_rows;
    if missing > 0 {
        return Some(format!(
            "The NCI Thesaurus did not return every record: {missing} missing, so drugs may be \
             missing here. Ask again."
        ));
    }
    match (query.target(), query.query()) {
        (Some(target), _) if listed.rows.is_empty() => Some(format!(
            "The NCI Thesaurus was asked and ties no drug to {target}. That does not say that \
             there is none: many are known only from their trials."
        )),
        (Some(_), _) => Some(
            "Many drugs are known only from their trials and are not here; the next call lists \
             those."
                .into(),
        ),
        (None, Some(name)) if listed.rows.is_empty() => Some(format!(
            "The NCI Thesaurus was asked and has no drug named {name}."
        )),
        _ => None,
    }
}

fn left_out(listed: &Listed) -> Option<String> {
    let classes = (!listed.unopened.is_empty()).then(|| {
        let names = listed.unopened.join(", ");
        format!("classes of drugs, not opened: {names}")
    });
    let parts: Vec<_> = [
        (listed.unread_rows, "records that NCI did not return"),
        (listed.retired, "drugs whose record NCI has retired"),
        (
            listed.shortened,
            "drugs with more other names than the five shown",
        ),
    ]
    .into_iter()
    .filter(|(count, _)| *count > 0)
    .map(|(count, what)| format!("{what}: {count}"))
    .chain(classes)
    .collect();
    (!parts.is_empty()).then(|| parts.join("; "))
}

/// Where else drugs of the target are: in its trials, and at ChEMBL.
fn elsewhere(cx: &Ctx<'_>, target: &Text, protein: Option<ProteinInput>, out: &mut Outcome) {
    if matches!(out.body, ReplyData::Usage(_)) {
        return;
    }
    out.next.push(Step::run(
        StepKind::Pivot,
        &[Source::ClinicalTrialsGov],
        Request::SearchTrial(TrialSearch::drugs_against(target.clone())),
        cx.fresh,
    ));
    if let Some(protein) = protein {
        out.next.push(Step::run(
            StepKind::Pivot,
            &[Source::Chembl],
            Request::GetProtein(ProteinGet::drugs_on(protein)),
            cx.fresh,
        ));
    }
}
