//! A name with a hyphen, a point or the like that HGNC gives to one gene, while another gene has
//! the same letters: TSC-1 is CCL26 and COX-2 PTGER2 in HGNC (1746). HGNC's own file shows which
//! names are in doubt; no other name is asked about. No rule of spelling decides which gene is
//! meant. UniProt and the NCI Thesaurus do, by what each says of exactly this spelling.
use biodata::{Gene, GeneMatch, GeneSymbol, MatchKind};
use biomcp_adapters::uniprot;
use biomcp_fetch::{Leg, RequestError};
use biomcp_types::{Source, Status, StepKind};

use super::name_rule::{Unlisted, ask_exact_names, by_name, symbols};
use crate::{Outcome, status};

type Named = (Gene, GeneMatch);

/// A name that HGNC gives to one gene as an alias or previous symbol, while its letters are
/// another gene's.
pub(crate) struct Doubt {
    /// The gene that HGNC gives the name.
    listed: Named,
    /// The other gene whose approved symbol has the same letters.
    letters: Option<Named>,
    /// The other genes that have the same letters as an alias or previous symbol.
    aliases: Vec<Named>,
    /// The genes that UniProt gives the name.
    uniprot: Vec<Named>,
    /// Why HGNC could not be read for the letters.
    unread: Option<RequestError>,
}

/// The doubt about a name, or none when HGNC has its letters for no other gene.
pub(crate) fn doubted(hgnc: &Leg<'_>, text: &str, genes: &[Named]) -> Option<Doubt> {
    let [listed @ (_, matched)] = genes else {
        return None;
    };
    let letters: String = text.chars().filter(|c| c.is_alphanumeric()).collect();
    if !matches!(matched.kind, MatchKind::Alias | MatchKind::PreviousSymbol) || letters == text {
        return None;
    }
    let mut doubt = Doubt {
        listed: listed.clone(),
        letters: None,
        aliases: Vec::new(),
        uniprot: Vec::new(),
        unread: None,
    };
    match super::unmarked_genes(hgnc, &letters) {
        Ok(genes) => {
            for gene in genes {
                if same(&gene, listed) || by_name(&gene) {
                    continue;
                }
                if gene.1.kind == MatchKind::Symbol && doubt.letters.is_none() {
                    doubt.letters = Some(gene);
                } else {
                    doubt.aliases.push(gene);
                }
            }
        }
        Err(error) => doubt.unread = Some(error),
    }
    let clear = doubt.letters.is_none() && doubt.aliases.is_empty() && doubt.unread.is_none();
    (!clear).then_some(doubt)
}

/// Ask UniProt for a doubted name; the NCI Thesaurus is to be asked next.
pub(super) fn ask_uniprot(
    hgnc: &Leg<'_>,
    uniprot: &Leg<'_>,
    (text, mut doubt): (&str, Doubt),
    mut out: Unlisted,
) -> Unlisted {
    if let Some(error) = doubt.unread {
        let why = format!("HGNC could not be read for another gene with the letters of {text}.");
        out.unsettled.push((Source::Hgnc, why));
        out.errors.push((Source::Hgnc, error));
        out.by = Source::Hgnc;
        out.genes = vec![doubt.listed];
        return out;
    }
    ask_exact_names(hgnc, uniprot, text, uniprot::gene_or_protein_name, &mut out);
    doubt.uniprot = std::mem::take(&mut out.genes);
    out.open = false;
    out.unknown = true;
    out.doubt = Some(doubt);
    out
}

impl Doubt {
    /// Open the one gene that the sources mean, or offer every candidate.
    pub(super) fn settle(mut self, text: &str, mut ncit: Vec<Named>, out: &mut Unlisted) {
        let unread = !out.errors.is_empty();
        let chosen = if self.letters.is_some() {
            self.by_symbol(&ncit, unread)
        } else {
            // A gene whose names do not have the letters is no candidate: UniProt gives PD-1 to
            // RPL17.
            let known = |gene: &Named| has(&self.aliases, gene) || same(gene, &self.listed);
            ncit.retain(known);
            let mut uniprot = std::mem::take(&mut self.uniprot);
            uniprot.retain(known);
            self.uniprot = uniprot;
            Some(self.by_alias(&ncit, unread))
        };
        let chosen = chosen.cloned();
        out.by = Source::Hgnc;
        out.open = false;
        out.genes = chosen.into_iter().collect();
        let known = [&self.listed].into_iter().chain(&self.letters);
        for gene in known.chain(&self.uniprot).chain(&ncit) {
            if !has(&out.genes, gene) && !has(&out.others, gene) {
                out.others.push(gene.clone());
            }
        }
        for gene in &self.aliases {
            if !has(&out.genes, gene) && !has(&out.others, gene) {
                out.same_letters.push(gene.0.symbol.clone());
            }
        }
        if out.others.is_empty() {
            return;
        }
        out.note = Some(
            self.note(text, &ncit, (out.genes.first(), &out.others), |source| {
                out.error(source).is_none()
            }),
        );
        if out.genes.is_empty() {
            out.genes.clone_from(&out.others);
        }
    }

    /// Where the letters are another gene's symbol, HGNC decides nothing. Of two sources that know
    /// the name, both must give it to the gene; one decides when the other does not list it, but
    /// not when the other was not read.
    fn by_symbol(&self, ncit: &[Named], unread: bool) -> Option<&Named> {
        if unread {
            return None;
        }
        let mut meant: Vec<&Named> = self.uniprot.iter().chain(ncit).collect();
        if !self.uniprot.is_empty() && !ncit.is_empty() {
            meant = self.uniprot.iter().filter(|gene| has(ncit, gene)).collect();
        }
        let [one] = meant.as_slice() else {
            return None;
        };
        // A gene that only other sources bring in is offered, never opened.
        let mut own = [&self.listed].into_iter().chain(&self.letters);
        own.find(|gene| same(gene, one))
    }

    /// Where the letters are only another gene's alias, HGNC's gene stays, unless UniProt gives
    /// the name to one other gene alone, and NCI to that gene and no third one. NCI's record of
    /// PTGER2 lists COX-2, as HGNC does.
    fn by_alias(&self, ncit: &[Named], unread: bool) -> &Named {
        let mut others = ncit.iter().filter(|gene| !same(gene, &self.listed));
        match (self.uniprot.as_slice(), others.next(), others.next()) {
            ([one], Some(other), None) if !unread && same(one, other) => one,
            _ => &self.listed,
        }
    }

    /// The facts are the first sentence, which a change that decides the gene keeps.
    fn note(
        &self,
        text: &str,
        ncit: &[Named],
        (chosen, others): (Option<&Named>, &[Named]),
        read: impl Fn(Source) -> bool,
    ) -> String {
        let mut note = format!("HGNC lists {text} as a name of {}", self.listed.0.symbol);
        if let Some((gene, _)) = &self.letters {
            note.push_str(&format!(", and {} is another gene", gene.symbol));
        }
        let says = [
            (Source::UniProt, "UniProt", self.uniprot.as_slice()),
            (Source::Ncit, "the NCI Thesaurus", ncit),
        ];
        for (source, name, genes) in says {
            if !genes.is_empty() {
                note.push_str(&format!("; {name} gives it to {}", symbols(genes)));
            } else if read(source) {
                note.push_str(&format!("; {name} does not list it"));
            }
        }
        match chosen {
            Some((gene, _)) => note.push_str(&format!(
                ". This answer is for {}, and next opens {}.",
                gene.symbol,
                symbols(others)
            )),
            None => note.push_str(&format!(
                ". None is chosen, so ask again with one of {}.",
                symbols(others)
            )),
        }
        note
    }
}

fn has(genes: &[Named], gene: &Named) -> bool {
    genes.iter().any(|one| same(one, gene))
}

fn same((one, _): &Named, (other, _): &Named) -> bool {
    one.hgnc_id == other.hgnc_id
}

/// Offer the other genes that the typed name may mean. A search that `found` nothing for the one
/// it took has not answered for the name.
pub(crate) fn offer_others(
    out: &mut Outcome,
    at: biodata::Text,
    found: bool,
    offer: impl Fn(&GeneSymbol, biodata::Text) -> crate::next::Step,
) {
    let others = std::mem::take(&mut out.other_genes);
    let mut steps = Vec::new();
    for gene in &others {
        let text = biodata::Text::new(gene.as_str());
        if let Some(text) = crate::next::checked(text, Source::Hgnc, &mut out.problems) {
            steps.push(offer(gene, text));
        }
    }
    steps.retain(|step| !out.next.contains(step));
    if steps.is_empty() {
        return;
    }
    if found {
        // A reply keeps its first few steps; only its next page goes before these.
        let at = usize::from(
            out.next
                .first()
                .is_some_and(|step| step.0 == StepKind::Page),
        );
        out.next.splice(at..at, steps);
        return;
    }
    out.next.splice(0..0, steps);
    if matches!(out.status(), Status::Complete | Status::Absent) {
        status::item(out, true, false, true);
        status::missing(out, at, Source::Hgnc, None);
    }
}
