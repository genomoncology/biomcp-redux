//! One rule for every command that takes a gene name (1421): look the name up in HGNC first,
//! as `get gene` does, then search the approved symbol, offer every candidate of an ambiguous
//! alias, or say the lookup failed. A name counts only when a source lists it (1735). One that
//! HGNC does not list as typed is looked up in UniProt's exact names, then among HGNC's names
//! without their hyphens and spaces, then in the NCI Thesaurus.
use biodata::{Gene, GeneMatch, GeneSymbol, MatchKind};
use biomcp_adapters::{hgnc, ncit, uniprot};
use biomcp_fetch::{CommandDeadline, Deadline, KeyKind, Leg, RequestError};
use biomcp_types::{Source, SourceOutcome, SourceState};

use crate::{Ctx, Outcome, status};

/// What a typed gene name means to HGNC.
pub(crate) enum GeneName {
    /// One current gene: search its approved symbol.
    One(Box<Gene>),
    /// An alias or previous symbol of several current genes: search none of them as a guess.
    Several(Vec<GeneSymbol>),
    /// HGNC names no current gene: the name stands as typed.
    Unknown,
    /// HGNC could not be read: the name stands as typed and the answer is unsettled.
    Failed,
    /// The caller turned HGNC off: the name stands as typed, as asked.
    Skipped,
}

/// The meaning of a typed gene name and the HGNC source row that says how it was read.
pub(crate) struct NamedGene {
    pub(crate) name: GeneName,
    pub(crate) source: Option<SourceOutcome>,
    /// The rows of UniProt and the NCI Thesaurus, when HGNC listed nothing and they were asked.
    pub(crate) synonyms: Vec<SourceOutcome>,
    /// What kept those sources from settling the name, even where one gene is searched.
    pub(crate) gap: Option<Gap>,
    /// Says that a switched-off source was never asked, on HGNC's row: a skipped source's row
    /// carries no notice.
    pub(crate) unchecked: Vec<String>,
    /// The other genes that a name HGNC gives to one gene may mean (1746).
    pub(crate) others: Vec<GeneSymbol>,
    /// The genes that only share its letters, and that no source gives the name.
    pub(crate) same_letters: Vec<GeneSymbol>,
}

impl NamedGene {
    fn skipped() -> Self {
        Self {
            name: GeneName::Skipped,
            source: None,
            synonyms: Vec::new(),
            gap: None,
            unchecked: Vec::new(),
            others: Vec::new(),
            same_letters: Vec::new(),
        }
    }

    /// The symbol to send to a source: the approved one, or the name as typed.
    pub(crate) fn symbol<'a>(&'a self, typed: &'a GeneSymbol) -> &'a GeneSymbol {
        match &self.name {
            GeneName::One(gene) => &gene.symbol,
            _ => typed,
        }
    }

    /// Settle the reply by [`Self::settle_only`] and offer the search for each other gene that
    /// the name may mean, so that the note about them and the call for them come together (1746).
    /// A search that `found` nothing for the gene it took is `partial`.
    pub(crate) fn settle(
        self,
        out: &mut Outcome,
        at: biodata::Text,
        found: impl Fn(&Outcome) -> bool,
        offer: impl Fn(&GeneSymbol, biodata::Text) -> crate::next::Step,
    ) {
        self.settle_only(out, at.clone());
        let found = found(out);
        super::offer_others(out, at, found, offer);
    }

    /// Put the HGNC row first and settle the reply by the one rule: several genes leave an
    /// otherwise complete answer `partial`, naming the typed gene as what is missing; a failed
    /// lookup's row makes the reply `partial` where the reply is settled. The reply keeps the
    /// other genes of the name for its caller, which a change may decide between.
    pub(crate) fn settle_only(self, out: &mut Outcome, at: biodata::Text) {
        let several = matches!(self.name, GeneName::Several(_));
        let open = matches!(self.name, GeneName::Failed) || self.gap.is_some();
        out.sources.splice(0..0, self.synonyms);
        out.other_genes = self.others;
        out.same_letters = self.same_letters;
        if let Some(mut source) = self.source {
            for unchecked in self.unchecked {
                source.guide(unchecked);
            }
            out.sources.insert(0, source);
        }
        // A name searched as typed without knowing what it means is never settled either.
        let unsettled = match out.status() {
            biomcp_types::Status::Complete => several || open,
            biomcp_types::Status::Absent => open,
            _ => false,
        };
        if unsettled {
            status::item(out, true, false, true);
        }
        if several || unsettled || self.gap.is_some() {
            let (source, reason) = self.gap.unwrap_or((Source::Hgnc, None));
            status::missing(out, at, source, reason);
        }
    }
}

/// Run a command that takes one gene by the rule (1427): look the typed name up first, run the
/// command for the gene it names (or the name as typed), offer one step per gene when the name
/// is an alias of several, and settle the reply. `at` is where the reply echoes the typed gene.
///
/// A source can still list a gene under a symbol HGNC has retired, as CPIC lists GBA1 as GBA.
/// When the approved symbol finds nothing (`found` says no), the gene's previous HGNC symbols
/// are tried in turn, the typed one first, and the reply says which name answered. A previous
/// symbol is tried only when HGNC names this gene alone by it, so no other gene's rows answer.
pub(crate) fn run_named(
    cx: &Ctx<'_>,
    typed: &GeneSymbol,
    at: biodata::Text,
    found: impl Fn(&Outcome) -> bool,
    run: impl Fn(&GeneSymbol) -> Outcome,
    offer: impl Fn(&GeneSymbol) -> crate::next::Step,
) -> Outcome {
    run_by_rule(cx, typed, at, found, run, offer, (NameUse::Gene, None))
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum NameUse {
    Gene,
    ProteinSearch,
}

/// [`run_named`] for a command whose reply says what the name was used for.
pub(crate) fn run_named_for(
    cx: &Ctx<'_>,
    typed: &GeneSymbol,
    at: biodata::Text,
    found: impl Fn(&Outcome) -> bool,
    run: impl Fn(&GeneSymbol) -> Outcome,
    offer: impl Fn(&GeneSymbol) -> crate::next::Step,
    usage: NameUse,
) -> Outcome {
    run_by_rule(cx, typed, at, found, run, offer, (usage, None))
}

/// A source that can say in one request which previous symbols it lists (1677).
pub(crate) struct Listing<'a, 'f> {
    /// The command's one deadline: the HGNC reads take what the source's reads leave of it.
    pub(crate) deadline: Deadline<'a>,
    /// Keep the symbols the source lists, in the order given, and settle the approved symbol's
    /// reply when the source could not say.
    pub(crate) keep: &'f dyn Fn(&mut Outcome, Vec<GeneSymbol>) -> Vec<GeneSymbol>,
    /// The same question again, offered when HGNC could not check the previous symbols.
    pub(crate) retry: crate::next::Step,
}

/// [`run_named`] with the source's own listing of previous symbols, when it has one.
pub(crate) fn run_listed<'a>(
    cx: &Ctx<'a>,
    typed: &GeneSymbol,
    at: biodata::Text,
    found: impl Fn(&Outcome) -> bool,
    run: impl Fn(&GeneSymbol) -> Outcome,
    offer: impl Fn(&GeneSymbol) -> crate::next::Step,
    listing: Option<Listing<'a, '_>>,
) -> Outcome {
    run_by_rule(cx, typed, at, found, run, offer, (NameUse::Gene, listing))
}

fn run_by_rule<'a>(
    cx: &Ctx<'a>,
    typed: &GeneSymbol,
    at: biodata::Text,
    found: impl Fn(&Outcome) -> bool,
    run: impl Fn(&GeneSymbol) -> Outcome,
    offer: impl Fn(&GeneSymbol) -> crate::next::Step,
    (usage, listing): (NameUse, Option<Listing<'a, '_>>),
) -> Outcome {
    let within = listing.as_ref().map(|listing| listing.deadline);
    let (command, mut deadline) = opened(cx, within);
    let mut problems = Vec::new();
    let mut named = lookup(cx, typed, &mut deadline, &mut problems, usage);
    if let Some(command) = command {
        command.finish(deadline.remaining());
    }
    let mut out = run(named.symbol(typed));
    if let GeneName::One(gene) = &named.name
        && !found(&out)
    {
        let (mut names, read) = previous_symbols(cx, gene, typed, within);
        if let (Some(row), Some(read)) = (named.source.as_mut(), read.as_ref()) {
            status::retain_source_state(row, read);
        }
        // A previous symbol HGNC could not check may be the one the source lists.
        let mut unread = matches!(&read, Some(row) if row.state == SourceState::Failed);
        if let Some(listing) = &listing {
            names = (listing.keep)(&mut out, names);
        }
        for name in names {
            let again = run(&name);
            if !found(&again) {
                continue;
            }
            if let Some(source) = named.source.as_mut() {
                // What is said of the other genes of the name stays beside the call for them.
                if named.others.is_empty() {
                    source.notices.retain(|notice| {
                        !matches!(notice, biomcp_types::SourceNotice::RequestGuidance { .. })
                    });
                }
                if usage == NameUse::ProteinSearch {
                    source.guide(format!(
                        "{name} is a previous HGNC symbol of {}. {}",
                        gene.symbol,
                        protein_note(&name)
                    ));
                } else {
                    source.guide(format!(
                        "{name} is a previous HGNC symbol of {}; the source lists nothing under {} \
                         and lists the gene as {name}, so this answer is for {name}.",
                        gene.symbol, gene.symbol
                    ));
                }
            }
            out = again;
            unread = false;
            break;
        }
        if let Some(listing) = listing.filter(|_| unread) {
            if let Some(source) = named.source.as_mut() {
                source.guide(format!(
                    "HGNC could not be read to check the previous symbols of {}, so the source \
                     may list the gene under one of them.",
                    gene.symbol
                ));
            }
            if out.status() == biomcp_types::Status::Complete {
                out.next.push(listing.retry);
            }
            named.name = GeneName::Failed;
        }
    }
    status::append(&mut out.problems, problems);
    if let GeneName::Several(genes) = &named.name {
        out.next.splice(0..0, genes.iter().map(&offer));
        // A source that knows no gene by the typed name finds nothing or refuses it; the answer
        // is then the candidates, not a failure or an absence.
        if matches!(
            out.status(),
            biomcp_types::Status::Failed | biomcp_types::Status::Absent
        ) {
            status::item(&mut out, true, false, true);
        }
    }
    named.settle(&mut out, at, found, |gene, _| offer(gene));
    out
}

/// The deadline a stage runs under: the command's own, or a new one to finish with the stage.
fn opened<'a>(
    cx: &Ctx<'a>,
    within: Option<Deadline<'a>>,
) -> (Option<CommandDeadline<'a>>, Deadline<'a>) {
    if let Some(deadline) = within {
        return (None, deadline);
    }
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    (Some(command), deadline)
}

/// The gene's previous HGNC symbols that HGNC names this gene alone by, the typed one first,
/// and the HGNC row of the reads that checked them when any were read.
fn previous_symbols<'a>(
    cx: &Ctx<'a>,
    gene: &Gene,
    typed: &GeneSymbol,
    within: Option<Deadline<'a>>,
) -> (Vec<GeneSymbol>, Option<SourceOutcome>) {
    let mut names: Vec<&GeneSymbol> = gene
        .previous_symbols
        .iter()
        .filter(|name| !name.as_str().eq_ignore_ascii_case(gene.symbol.as_str()))
        .collect();
    names.sort_by_key(|name| !name.as_str().eq_ignore_ascii_case(typed.as_str()));
    if names.is_empty() || cx.fetch.disabled(Source::Hgnc) {
        return (Vec::new(), None);
    }
    let (command, deadline) = opened(cx, within);
    let leg = cx.fetch.leg(&hgnc::SPEC, deadline).fresh(cx.fresh);
    let mut kept = Vec::new();
    let mut error = None;
    for name in names {
        match super::named_genes(&leg, name.as_str()) {
            Ok(named) => {
                if let [(only, _)] = named.value.as_slice()
                    && only.hgnc_id == gene.hgnc_id
                {
                    kept.push(name.clone());
                }
            }
            Err(failed) => {
                // A name HGNC could not check is never tried: it might name another gene.
                error = Some(failed);
                break;
            }
        }
    }
    let remaining = leg.remaining();
    let read = status::source(Source::Hgnc, leg.finish(), error);
    if let Some(command) = command {
        command.finish(remaining);
    }
    (kept, Some(read))
}

/// Whether a reply holds anything: not absent, and a counted page counts some rows.
pub(crate) fn found(out: &Outcome) -> bool {
    out.status() != biomcp_types::Status::Absent
        && out.page.as_ref().is_none_or(|page| page.total > 0)
}

/// Look a typed gene name up in HGNC once, before any source is asked.
pub(crate) fn gene_name<'a>(
    cx: &Ctx<'a>,
    typed: &GeneSymbol,
    deadline: &mut Deadline<'a>,
    problems: &mut Vec<biomcp_types::Problem>,
) -> NamedGene {
    lookup(cx, typed, deadline, problems, NameUse::Gene)
}

pub(crate) fn protein_note(symbol: &GeneSymbol) -> String {
    format!(
        "UniProt was searched for {symbol}. Results can include genes that list {symbol} as a synonym."
    )
}

fn lookup<'a>(
    cx: &Ctx<'a>,
    typed: &GeneSymbol,
    deadline: &mut Deadline<'a>,
    problems: &mut Vec<biomcp_types::Problem>,
    usage: NameUse,
) -> NamedGene {
    if cx.fetch.disabled(Source::Hgnc) {
        return NamedGene::skipped();
    }
    let leg = cx.fetch.leg(&hgnc::SPEC, *deadline).fresh(cx.fresh);
    let started = leg.remaining();
    let text = typed.as_str();
    let (mut named, missing, doubt) = match super::lookup_name(&leg, text) {
        Ok((named, missing)) => {
            status::append(problems, named.problems);
            let doubt = super::doubted(&leg, text, &named.value);
            (Ok(named.value), missing, doubt)
        }
        Err(error) => (Err(error), false, None),
    };
    let (mut others, mut same_letters) = (Vec::new(), Vec::new());
    let mut synonyms = Vec::new();
    let (mut note, mut gap, mut open, mut unchecked) = (None, None, false, Vec::new());
    let mut error = named.as_ref().err().copied();
    *deadline = deadline.after_stage(started.saturating_sub(leg.remaining()));
    if missing || doubt.is_some() {
        let names = cx.fetch.leg(&uniprot::SPEC, *deadline).fresh(cx.fresh);
        let started = names.remaining();
        let mut found = other_sources(&leg, &names, (text, doubt), usage);
        *deadline = deadline.after_stage(started.saturating_sub(names.remaining()));
        let thesaurus = found.unknown.then(|| {
            let thesaurus = ncit_leg(cx, *deadline);
            let started = thesaurus.remaining();
            ask_ncit(&leg, &thesaurus, &mut [(text, &mut found)], usage);
            *deadline = deadline.after_stage(started.saturating_sub(thesaurus.remaining()));
            thesaurus
        });
        gap = found.gap();
        open = found.open;
        error = found.error(Source::Hgnc).or(error);
        let legs = [
            Some((Source::UniProt, names)),
            thesaurus.map(|leg| (Source::Ncit, leg)),
        ];
        for (source, leg) in legs.into_iter().flatten() {
            let mut row = status::source(source, leg.finish(), found.error(source));
            found.guide(&mut row);
            synonyms.push(row);
        }
        status::append(problems, found.problems);
        others = symbols_of(&found.others);
        same_letters = found.same_letters;
        note = found.note;
        unchecked = found.unchecked;
        named = Ok(found.genes);
    }
    let also = also(&leg, text, &mut named, usage);
    error = error.or(named.as_ref().err().copied());
    let mut source = status::source(Source::Hgnc, leg.finish(), error);
    let name = describe(
        typed,
        named.as_deref(),
        also.as_deref(),
        note,
        usage,
        open,
        &mut source,
    );
    let name = match name {
        GeneName::Unknown if gap.is_some() => GeneName::Failed,
        // An unsettled name offers even its only gene; none is searched as a guess.
        GeneName::One(gene) if open => GeneName::Several(vec![gene.symbol]),
        name => name,
    };
    if usage == NameUse::ProteinSearch && !matches!(name, GeneName::One(_)) {
        source.guide(protein_note(typed));
    }
    NamedGene {
        name,
        source: Some(source),
        synonyms,
        gap,
        unchecked,
        others,
        same_letters,
    }
}

fn symbols_of(genes: &[(Gene, GeneMatch)]) -> Vec<GeneSymbol> {
    genes.iter().map(|(gene, _)| gene.symbol.clone()).collect()
}

fn describe(
    typed: &GeneSymbol,
    named: Result<&[(Gene, GeneMatch)], &RequestError>,
    also: Option<&[(Gene, GeneMatch)]>,
    note: Option<String>,
    usage: NameUse,
    open: bool,
    source: &mut SourceOutcome,
) -> GeneName {
    let text = typed.as_str();
    let genes = match named {
        Ok(genes) => genes,
        Err(_) => {
            source.guide(format!(
                "HGNC could not be read to check whether {text} is another name of a gene; this \
                 answer is for {text} as typed."
            ));
            return GeneName::Failed;
        }
    };
    match (genes, note) {
        ([], Some(note)) => {
            source.guide(format!("{note} This answer is for {text} as typed."));
            GeneName::Unknown
        }
        ([], None) => {
            source.guide(format!(
                "HGNC names no current gene {text}; this answer is for {text} as typed."
            ));
            GeneName::Unknown
        }
        ([(gene, matched)], note) if usage == NameUse::ProteinSearch && !open => {
            let fact = |note: String| note.trim_end_matches('.').to_owned();
            let mut facts: Vec<String> = note.map(fact).into_iter().collect();
            if facts.is_empty() && text != gene.symbol.as_str() {
                facts.push(super::resolve::name_fact(text, gene, matched));
            }
            facts.extend(also.and_then(|others| super::resolve::also_fact(gene, others)));
            if !facts.is_empty() {
                facts.push(protein_note(&gene.symbol));
                source.guide(facts.join(". "));
            }
            one_or_several(genes)
        }
        (_, Some(note)) => {
            source.guide(note);
            one_or_several(genes)
        }
        ([(gene, _)], None) => {
            let note = super::named_note(text, genes);
            let also = also.and_then(|others| super::also_note(gene, others, false));
            for note in note.into_iter().chain(also) {
                source.guide(note);
            }
            one_or_several(genes)
        }
        (_, None) => {
            source.guide(several_note(text, genes));
            one_or_several(genes)
        }
    }
}

/// The other genes a typed approved symbol is also an alias or previous symbol of (1430); a
/// failed read leaves the name unsettled, as any failed HGNC read does. A protein search shows
/// those genes' proteins too, so it names them however the symbol was reached.
fn also(
    leg: &Leg<'_>,
    text: &str,
    named: &mut Result<Vec<(Gene, GeneMatch)>, RequestError>,
    usage: NameUse,
) -> Option<Vec<(Gene, GeneMatch)>> {
    let gene = match named.as_deref() {
        Ok([(gene, matched)])
            if usage == NameUse::ProteinSearch
                || matched.kind == MatchKind::Symbol
                    && text.eq_ignore_ascii_case(gene.symbol.as_str()) =>
        {
            gene
        }
        _ => return None,
    };
    match super::also_named(leg, gene) {
        Ok(others) => Some(others),
        Err(error) => {
            *named = Err(error);
            None
        }
    }
}

/// The source that left a name unsettled, and why when it failed.
pub(crate) type Gap = (Source, Option<biomcp_types::Reason>);

/// Whether HGNC holds a gene that another source ties to a name.
enum Added {
    Listed,
    Unlisted,
    Unread,
}

/// What the other sources, or HGNC's names without their marks, say of a name that HGNC does not
/// list as typed.
pub(crate) struct Unlisted {
    /// The genes to offer. One is the answer unless the name is `open`.
    pub(crate) genes: Vec<(Gene, GeneMatch)>,
    /// The source that gives the genes the name.
    pub(crate) by: Source,
    /// Another gene may carry the name, so no gene is chosen, however few are offered.
    pub(crate) open: bool,
    /// Neither HGNC nor UniProt lists the name, so the NCI Thesaurus is to be asked.
    pub(crate) unknown: bool,
    /// What HGNC and UniProt say of a name that HGNC gives to one gene and that may be another's
    /// (1746), until the NCI Thesaurus is asked.
    pub(super) doubt: Option<super::Doubt>,
    /// The other genes that such a name may mean, beside the one in `genes`.
    pub(crate) others: Vec<(Gene, GeneMatch)>,
    /// The genes that only share its letters, and that no source gives the name.
    pub(crate) same_letters: Vec<GeneSymbol>,
    /// What the reply says of the name on HGNC's row.
    pub(crate) note: Option<String>,
    /// What a source's names did not settle, for its own row.
    pub(crate) unsettled: Vec<(Source, String)>,
    /// Says that a source is switched off, for HGNC's row.
    pub(crate) unchecked: Vec<String>,
    pub(crate) errors: Vec<(Source, RequestError)>,
    pub(crate) problems: Vec<biomcp_types::Problem>,
}

impl Unlisted {
    /// The gap that leaves the reply `partial` when the name is not settled.
    pub(crate) fn gap(&self) -> Option<Gap> {
        if self.unsettled.is_empty() && self.unchecked.is_empty() {
            return None;
        }
        let failed = self.errors.first();
        failed
            .map(|(source, error)| (*source, status::reason(*error)))
            .or_else(|| Some((self.unsettled.first()?.0, None)))
    }

    pub(crate) fn error(&self, source: Source) -> Option<RequestError> {
        let mut errors = self.errors.iter();
        errors
            .find(|(of, _)| *of == source)
            .map(|(_, error)| *error)
    }

    /// Put what the source did not settle on its row.
    pub(crate) fn guide(&self, row: &mut SourceOutcome) {
        for (source, why) in &self.unsettled {
            if *source == row.source {
                row.guide(why.clone());
            }
        }
    }

    pub(super) fn leave_open(&mut self, source: Source, why: String) {
        self.open = true;
        self.unsettled.push((source, why));
    }

    pub(super) fn switched_off(&mut self, source: Source, why: String) {
        self.unchecked.push(why);
        let error = biomcp_fetch::SourceError::disabled(source).into();
        self.errors.push((source, error));
    }

    /// Add the gene that HGNC holds under what a source ties to the name. `whose` names that
    /// gene when HGNC cannot be read.
    fn add(
        &mut self,
        hgnc_leg: &Leg<'_>,
        (kind, key, matched): (KeyKind, &str, MatchKind),
        (source, whose): (Source, String),
    ) -> Added {
        let found = match super::resolve::one_by(hgnc_leg, kind, key, matched) {
            Ok(found) => found,
            Err(error) => {
                self.genes.clear();
                self.leave_open(source, format!("HGNC could not be read to match {whose}."));
                self.errors.push((Source::Hgnc, error));
                return Added::Unread;
            }
        };
        let Some(found) = found else {
            return Added::Unlisted;
        };
        let mut seen = self.genes.iter();
        if !seen.any(|(seen, _)| seen.hgnc_id == found.0.hgnc_id) {
            self.genes.push(found);
        }
        Added::Listed
    }

    /// An old copy, or HGNC alone, can still show a gene that carries the name, never that no
    /// other does.
    fn old_copy(&mut self, source: Source, why: String) {
        if self.genes.is_empty() {
            self.leave_open(source, why);
        } else {
            self.unsettled.push((source, why));
        }
    }

    /// Say which source gives the found genes the name, or that the name is not settled.
    fn finish(&mut self, text: &str, usage: NameUse) {
        let lists = match self.by {
            Source::Ncit => "the NCI Thesaurus ties it to",
            _ => "UniProt lists it as a gene-name synonym of",
        };
        self.note = match (usage, self.genes.as_slice()) {
            (_, []) => self.gap().map(|_| {
                format!(
                    "HGNC does not list {text}, and whether it is another name of a gene is not \
                     settled."
                )
            }),
            (_, genes) if self.open => Some(open_note(text, genes, lists)),
            (NameUse::ProteinSearch, [(gene, _)]) => Some(match self.by {
                Source::Ncit => format!("The NCI Thesaurus ties {text} to {}", gene.symbol),
                _ => format!(
                    "UniProt lists {text} as a gene-name synonym of {}",
                    gene.symbol
                ),
            }),
            (_, genes) => Some(synonym_note(text, genes, lists)),
        };
    }
}

/// Ask the other sources for a name that HGNC does not list as typed, or that is in `doubt`.
pub(crate) fn other_sources(
    hgnc: &Leg<'_>,
    uniprot: &Leg<'_>,
    (text, doubt): (&str, Option<super::Doubt>),
    usage: NameUse,
) -> Unlisted {
    let out = Unlisted {
        genes: Vec::new(),
        by: Source::UniProt,
        open: false,
        unknown: false,
        doubt: None,
        others: Vec::new(),
        same_letters: Vec::new(),
        note: None,
        unsettled: Vec::new(),
        unchecked: Vec::new(),
        errors: Vec::new(),
        problems: Vec::new(),
    };
    match doubt {
        Some(doubt) => super::spelling::ask_uniprot(hgnc, uniprot, (text, doubt), out),
        None => unlisted(hgnc, uniprot, text, usage, out),
    }
}

/// Read a name HGNC does not list as typed through UniProt's exact names, then through HGNC's
/// names without their hyphens and spaces. Only a current, whole and readable read of UniProt
/// that finds nothing, or a source the caller switched off, lets the next one be tried (1675).
fn unlisted(
    hgnc: &Leg<'_>,
    uniprot: &Leg<'_>,
    text: &str,
    usage: NameUse,
    mut out: Unlisted,
) -> Unlisted {
    let unmarked = super::unmarked_genes(hgnc, text);
    // Free text, such as Factor VIII, is no gene name UniProt could hold, unless HGNC lists it.
    let symbol = text.parse::<GeneSymbol>().is_ok();
    if !symbol && matches!(&unmarked, Ok(genes) if genes.is_empty()) {
        out.unknown = true;
        return out;
    }
    ask_exact_names(hgnc, uniprot, text, uniprot::gene_name, &mut out);
    if out.genes.is_empty() && !out.open {
        match unmarked {
            Ok(genes) if genes.is_empty() => out.unknown = true,
            Ok(genes) => {
                out.note = Some(unmarked_note(text, &genes, usage));
                out.by = Source::Hgnc;
                out.genes = genes;
                return out;
            }
            Err(error) => {
                let why = format!("HGNC could not be read for another spelling of {text}.");
                out.leave_open(Source::UniProt, why);
                out.errors.push((Source::Hgnc, error));
            }
        }
    }
    out.finish(text, usage);
    out
}

/// The longest wait for the NCI Thesaurus, so that a search still has time to run when it hangs.
/// It answered a gene name in 0.9 to 3.3 seconds on 2026-12-31.
const NCIT_WAIT: std::time::Duration = std::time::Duration::from_secs(8);

pub(crate) fn ncit_leg<'a>(cx: &Ctx<'a>, deadline: Deadline<'a>) -> Leg<'a> {
    let deadline = deadline.child(NCIT_WAIT);
    cx.fetch.leg(&ncit::SPEC, deadline).fresh(cx.fresh)
}

/// Look the `unknown` names up in the NCI Thesaurus, all in one request. NCI's gene number, never
/// a likeness, joins its gene to HGNC (1735).
pub(crate) fn ask_ncit(
    hgnc_leg: &Leg<'_>,
    ncit_leg: &Leg<'_>,
    names: &mut [(&str, &mut Unlisted)],
    usage: NameUse,
) {
    if ncit_leg.disabled_source(Source::Ncit) {
        for (text, out) in names {
            let why = format!(
                "The NCI Thesaurus was not checked for {text} because the source is switched off."
            );
            out.switched_off(Source::Ncit, why);
            match out.doubt.take() {
                Some(doubt) => doubt.settle(text, Vec::new(), out),
                None => out.finish(text, usage),
            }
        }
        return;
    }
    let texts: Vec<_> = names.iter().map(|(text, _)| *text).collect();
    let read = ncit::genes_named(ncit_leg, &texts);
    for (at, (text, out)) in names.iter_mut().enumerate() {
        out.by = Source::Ncit;
        let doubt = out.doubt.take();
        if doubt.is_some() {
            out.genes.clear();
        }
        match &read {
            Ok((named, stale)) => {
                if let Some(named) = named.get(at) {
                    let exact = doubt.is_some();
                    let named = named.iter().filter(|gene| gene.spelled || !exact);
                    if ncit_genes(hgnc_leg, text, named, out) && !exact {
                        ncit_settles(hgnc_leg, text, out);
                    }
                }
                if *stale {
                    let why = format!(
                        "The NCI Thesaurus's genes for {text} come from an older copy that could \
                         not be refreshed."
                    );
                    out.old_copy(Source::Ncit, why);
                }
            }
            Err(error) => {
                let why = format!("The NCI Thesaurus could not be read to check {text}.");
                out.old_copy(Source::Ncit, why);
                out.errors.push((Source::Ncit, *error));
            }
        }
        match doubt {
            Some(doubt) => {
                let given = std::mem::take(&mut out.genes);
                doubt.settle(text, given, out);
            }
            None => out.finish(text, usage),
        }
    }
}

/// Add the genes that NCI gives the name. False when HGNC could not be read for one.
fn ncit_genes<'n>(
    hgnc_leg: &Leg<'_>,
    text: &str,
    named: impl Iterator<Item = &'n ncit::NamedGene>,
    out: &mut Unlisted,
) -> bool {
    for found in named {
        let (number, key) = match (&found.hgnc, &found.ncbi) {
            (Some(id), _) => (id, (KeyKind::Id, id.to_string(), MatchKind::HgncId)),
            (None, Some(id)) => {
                let key = format!("entrez:{id}");
                (id, (KeyKind::Xref, key, MatchKind::EntrezId))
            }
            (None, None) => continue,
        };
        let whose = format!("NCI's gene {}, which has the name {text}", found.code);
        let key = (key.0, key.1.as_str(), key.2);
        match out.add(hgnc_leg, key, (Source::Ncit, whose)) {
            Added::Listed => {}
            Added::Unlisted => out.leave_open(
                Source::Ncit,
                format!(
                    "NCI's concept {} gives the name {text} to the gene with the number {number}, \
                     which HGNC does not list.",
                    found.code
                ),
            ),
            Added::Unread => return false,
        }
    }
    true
}

/// NCI gives a gene names of other things too: TIL, a kind of lymphocyte, is TLR1 there. So it
/// offers the gene, and opens it only when the name is a letter in front of one the gene has.
fn ncit_settles(hgnc_leg: &Leg<'_>, text: &str, out: &mut Unlisted) {
    let [(gene, _)] = out.genes.as_slice() else {
        return;
    };
    let why = match letter_before(hgnc_leg, text, gene) {
        Ok(true) => return,
        Ok(false) => format!(
            "NCI gives the name {text} to the gene {} or its protein, but the name may mean \
             something else.",
            gene.symbol
        ),
        Err(error) => {
            out.errors.push((Source::Hgnc, error));
            format!("HGNC could not be read for the names of {}.", gene.symbol)
        }
    };
    out.leave_open(Source::Ncit, why);
}

/// Whether a name is one letter in front of the gene's symbol, as cMET is, or of an alias that is
/// the gene's alone, as cAKT is, hyphens, spaces and letter case aside.
fn letter_before(hgnc_leg: &Leg<'_>, text: &str, gene: &Gene) -> Result<bool, RequestError> {
    let key = hgnc::unmarked(text);
    let mut rest = key.chars();
    if !rest.next().is_some_and(char::is_alphabetic) {
        return Ok(false);
    }
    let rest = rest.as_str();
    let same = |name: &str| hgnc::unmarked(name) == rest;
    Ok(same(gene.symbol.as_str())
        || gene.aliases.iter().any(|alias| same(alias.as_str()))
            && hgnc::lookup_unmarked(hgnc_leg, rest)?.len() == 1)
}

/// Whether the matched name is the gene's approved name, not a symbol or alias.
pub(super) fn by_name((gene, matched): &(Gene, GeneMatch)) -> bool {
    let name = gene.name.as_ref();
    name.is_some_and(|name| name.as_str() == matched.text.as_str())
}

fn one_or_several(genes: &[(Gene, GeneMatch)]) -> GeneName {
    match genes {
        [(gene, _)] => GeneName::One(Box::new(gene.clone())),
        _ => GeneName::Several(genes.iter().map(|(gene, _)| gene.symbol.clone()).collect()),
    }
}

/// Say which of HGNC's names the typed one is, hyphens and spaces aside, and whose.
fn unmarked_note(text: &str, genes: &[(Gene, GeneMatch)], usage: NameUse) -> String {
    match (usage, genes) {
        (NameUse::ProteinSearch, [found @ (gene, matched)]) if by_name(found) => {
            format!("HGNC gives {} the name {}", gene.symbol, matched.text)
        }
        (_, [found @ (gene, matched)]) if by_name(found) => format!(
            "HGNC gives {symbol} the name {}, so this answer is for {symbol}.",
            matched.text,
            symbol = gene.symbol
        ),
        (_, [found, _, ..]) if by_name(found) => several_note(text, genes),
        (NameUse::ProteinSearch, [(gene, matched)]) => format!(
            "HGNC does not list {text}. Spelled {}, it names {}",
            matched.text, gene.symbol
        ),
        (_, [(gene, matched)]) => format!(
            "HGNC does not list {text}; spelled {}, it names {symbol}, so this answer is for \
             {symbol}.",
            matched.text,
            symbol = gene.symbol
        ),
        _ => format!(
            "HGNC does not list {text}; hyphens and spaces aside, it names {} HGNC genes: {}; ask \
             again with one of them.",
            genes.len(),
            symbols(genes)
        ),
    }
}

pub(super) fn symbols(genes: &[(Gene, GeneMatch)]) -> String {
    let symbols: Vec<&str> = genes.iter().map(|(gene, _)| gene.symbol.as_str()).collect();
    symbols.join(", ")
}

/// Read UniProt's exact names, unless the caller switched UniProt off.
pub(super) fn ask_exact_names(
    hgnc_leg: &Leg<'_>,
    uniprot_leg: &Leg<'_>,
    text: &str,
    ask: fn(&Leg<'_>, &str) -> uniprot::GeneNameRead,
    out: &mut Unlisted,
) {
    if uniprot_leg.disabled_source(Source::UniProt) {
        let why = format!(
            "UniProt's exact gene names were not checked for {text} because the source is \
             switched off."
        );
        out.switched_off(Source::UniProt, why);
    } else {
        exact_names(hgnc_leg, text, ask(uniprot_leg, text), out);
    }
}

/// The current HGNC genes that UniProt's reviewed human entries give the name to, synonyms
/// included, for a name HGNC itself does not list (PM, 2026-12-08: HER1). An entry can hold
/// several genes; only the one that carries the name counts, by its own symbol (1675).
fn exact_names(hgnc_leg: &Leg<'_>, text: &str, read: uniprot::GeneNameRead, out: &mut Unlisted) {
    out.problems = read.problems;
    if let Some(error) = read.gap {
        let why = format!("UniProt's gene names could not be read in full to check {text}.");
        out.leave_open(Source::UniProt, why);
        out.errors.push((Source::UniProt, error));
    }
    for found in read.genes {
        let Some(primary) = found.symbol else {
            let why = format!(
                "UniProt record {} lists {text} for a gene it gives no symbol, so that gene \
                 could not be matched in HGNC.",
                found.record
            );
            out.leave_open(Source::UniProt, why);
            continue;
        };
        // HGNC lists no such alias, and biodata has no UniProt-synonym kind: the match is
        // what HGNC matched, the symbol UniProt gave; the notice says where it came from.
        let whose = format!("{primary}, a gene UniProt gives the name {text}");
        let key = (KeyKind::Symbol, primary.as_str(), MatchKind::Symbol);
        match out.add(hgnc_leg, key, (Source::UniProt, whose)) {
            Added::Listed => {}
            Added::Unlisted => out.leave_open(
                Source::UniProt,
                format!(
                    "UniProt record {} gives the name {text} to {primary}, which HGNC does not \
                     list as an approved symbol.",
                    found.record
                ),
            ),
            Added::Unread => return,
        }
    }
    if read.stale {
        let why = format!(
            "UniProt's gene names for {text} come from an older copy that could not be refreshed."
        );
        out.old_copy(Source::UniProt, why);
    }
}

/// Offer the genes of a name that another gene may also carry.
fn open_note(text: &str, genes: &[(Gene, GeneMatch)], lists: &str) -> String {
    format!(
        "HGNC does not list {text}; {lists} {}, but whether \
         another gene carries it is not settled, so none is chosen; ask again with {}.",
        symbols(genes),
        if genes.len() == 1 {
            "that symbol"
        } else {
            "one of them"
        }
    )
}

/// Say that a name came from another source's synonyms, not from HGNC.
fn synonym_note(text: &str, genes: &[(Gene, GeneMatch)], lists: &str) -> String {
    match genes {
        [(gene, _)] => format!(
            "HGNC does not list {text}; {lists} {symbol}, so this answer is for {symbol}.",
            symbol = gene.symbol
        ),
        _ => format!(
            "HGNC does not list {text}; {lists} {} genes: {}; ask again with one of them.",
            genes.len(),
            symbols(genes)
        ),
    }
}

fn several_note(text: &str, genes: &[(Gene, GeneMatch)]) -> String {
    format!(
        "{text} names {} HGNC genes: {}; ask again with one of them.",
        genes.len(),
        symbols(genes)
    )
}
