//! Which of NCI's concepts are the target that the caller names. NCI's codes join them: a gene has
//! the proteins that NCI links to it, whichever of the gene's names was typed.
use super::{
    ROWS,
    class::Names,
    joined_name,
    listing::{Listed, WITH_LINKS},
    raw::Concept,
    search,
};
use biodata::Gene;
use biomcp_fetch::{Leg, RequestError};
use std::collections::BTreeSet;

/// List every drug that NCI ties to the target: to `gene`, or to the words as typed when they
/// name no gene or when NCI has a target of its own under them.
pub fn drugs_of(leg: &Leg<'_>, typed: &str, gene: Option<&Gene>) -> Result<Listed, RequestError> {
    if let Some(gene) = gene
        && let Some(listed) = of_gene(leg, typed, gene)?
    {
        return Ok(listed);
    }
    let page = search(leg, typed, ("phrase", WITH_LINKS, ROWS))?;
    let concepts = page.concepts();
    let mut names = Names::default();
    names.add([typed]);
    let found = named(concepts, typed);
    let mut codes: BTreeSet<_> = found
        .iter()
        .filter(|concept| is_target(concept))
        .map(|concept| &concept.code)
        .collect();
    if codes.is_empty() {
        for gene in found.iter().filter(|concept| concept.is_gene()) {
            names.add_own(gene);
            codes.extend(gene.products());
        }
    }
    codes.extend(
        concepts
            .iter()
            .filter(|concept| form(concept, typed))
            .map(|concept| &concept.code),
    );
    let mut listed = Listed::of(&page);
    listed.as_typed = true;
    listed.fill(leg, concepts, &codes, names);
    Ok(listed)
}

/// The gene's drugs, or nothing when NCI has the typed name for another target: AKT is its own
/// group of proteins there, and AKT1 one of them.
fn of_gene(leg: &Leg<'_>, typed: &str, gene: &Gene) -> Result<Option<Listed>, RequestError> {
    let symbol = gene.symbol.as_str();
    let page = search(leg, symbol, ("phrase", WITH_LINKS, ROWS))?;
    let concepts = page.concepts();
    let mut names = Names::default();
    names.add([symbol]);
    names.add(gene.aliases.iter().map(biodata::Text::as_str));
    names.add(gene.previous_symbols.iter().map(|name| name.as_str()));
    let mut codes = BTreeSet::new();
    for concept in concepts.iter().filter(|concept| !concept.retired()) {
        if concept.is_gene_of(symbol) {
            names.add_own(concept);
            codes.extend(concept.products());
        } else if is_target(concept) && (is_protein(concept, gene) || form(concept, symbol)) {
            codes.insert(&concept.code);
        }
    }
    let mut listed = Listed::of(&page);
    if !typed.eq_ignore_ascii_case(symbol) {
        let own = search(leg, typed, ("match", WITH_LINKS, ROWS))?;
        listed.unread_rows += own.missing();
        if named(own.concepts(), typed)
            .iter()
            .any(|concept| is_target(concept) && !codes.contains(&concept.code))
        {
            return Ok(None);
        }
    }
    listed.fill(leg, concepts, &codes, names);
    Ok(Some(listed))
}

fn is_target(concept: &Concept) -> bool {
    !concept.retired() && concept.targeted_by().next().is_some()
}

/// Whether a target that carries the gene's symbol is the gene's protein. NCI doesn't link its
/// Oncogene K-Ras to the gene KRAS, and it calls interleukin-6 HGF too, so the symbol alone says
/// too little: a second name of the gene, or the symbol in the main name, settles it.
fn is_protein(concept: &Concept, gene: &Gene) -> bool {
    let symbol = gene.symbol.as_str();
    let has = |name: &str| {
        concept
            .own_names()
            .any(|own| own.name.eq_ignore_ascii_case(name))
    };
    let others = gene
        .previous_symbols
        .iter()
        .map(|name| name.as_str())
        .chain(
            gene.aliases
                .iter()
                .chain(&gene.name)
                .map(|name| name.as_str()),
        );
    has(symbol)
        && (concept
            .name
            .split(' ')
            .any(|word| joined_name(word) == joined_name(symbol))
            || others
                .filter(|name| !name.eq_ignore_ascii_case(symbol))
                .any(has))
}

/// The concepts with this name. Where NCI writes a name in the typed or in capital letters, only
/// those have it: Methionine is "Met", the receptor "MET".
fn named<'c>(concepts: &'c [Concept], text: &str) -> Vec<&'c Concept> {
    let capitals = text.to_uppercase();
    let written = |name: &str| name == text || name == capitals;
    let has = |same: &dyn Fn(&str) -> bool| -> Vec<_> {
        concepts
            .iter()
            .filter(|concept| concept.own_names().any(|name| same(&name.name)))
            .collect()
    };
    let in_case = has(&written);
    if in_case.is_empty() {
        has(&|name| name.eq_ignore_ascii_case(text))
    } else {
        in_case
    }
}

/// Whether the concept is an isoform or an altered form of the target. "ALK-5", "PD-1 Ligand 2"
/// and "TNF Receptor 8" start with a target's name too, and are other targets.
fn form(concept: &Concept, target: &str) -> bool {
    let word = |kind: &str| concept.name.split([' ', '-']).any(|word| word == kind);
    let isoform = word("Isoform") || word("Variant");
    concept.own_names().any(|own| {
        let Some(rest) = own
            .name
            .get(..target.len())
            .filter(|start| start.eq_ignore_ascii_case(target))
            .and_then(|start| own.name.get(start.len()..))
        else {
            return false;
        };
        if concept.is_altered() {
            return rest.starts_with([' ', '/', '.']);
        }
        [" Antigen", " Protein", " Gene Product"]
            .iter()
            .any(|kind| rest.eq_ignore_ascii_case(kind))
            || (isoform && rest.starts_with([' ', '-', '.', '(']))
    })
}
