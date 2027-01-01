//! Search a typed variant's other spellings, and its general text with its eligibility criteria.
use biodata::Text;
use biomcp_adapters::hgnc;
use biomcp_types::{
    ResolvedSearch, SourceNotice, SourceOutcome, TrialSearch, VariantSearch, VariantSpellings,
    variant_terms,
};

/// The registry request, and one notice per widened term.
pub(super) struct Widened {
    pub query: ResolvedSearch<TrialSearch>,
    pub notices: Vec<SourceNotice>,
}

/// A repeated gene can be an alias of several genes, so check its HGNC ID.
pub(super) fn repeated<'a>(
    cx: &crate::Ctx<'a>,
    query: &TrialSearch,
    gene: &biodata::Gene,
    out: &mut crate::Outcome,
    deadline: &mut biomcp_fetch::Deadline<'a>,
) -> Option<String> {
    if query.exact_term() || query.next_page().is_some() {
        return None;
    }
    // Match the longest name. Both it and the change can contain separators, and the name can be
    // written with a hyphen that HGNC does not write, as in B-RAF-V600E.
    let term = query.variant()?.as_str().trim();
    let typed = query.gene()?.to_string();
    let names: Vec<_> = [gene.symbol.as_str(), &typed]
        .into_iter()
        .chain(gene.aliases.iter().map(|v| v.as_str()))
        .chain(gene.previous_symbols.iter().map(|v| v.as_str()))
        .map(hgnc::unmarked)
        .collect();
    let (prefix, change) = term
        .match_indices([' ', '-', ':', '/'])
        .filter_map(|(at, mark)| {
            let (prefix, rest) = term.split_at_checked(at)?;
            let change = rest.strip_prefix(mark)?.trim_start();
            names
                .contains(&hgnc::unmarked(prefix))
                .then_some((prefix, change))
        })
        .next_back()?;
    let phrase = format!("{} {}", gene.symbol, residue_case(change));
    let protein = VariantSearch::shorthand_fields(&phrase);
    if protein.is_none() && !VariantSpellings::is_change(gene.symbol.as_str(), change) {
        return None;
    }
    // Restore residue case only to recover the usual alternative spellings.
    let change = protein
        .map(|(_, value)| value)
        .filter(|value| VariantSpellings::of(value, true).is_some())
        .unwrap_or(change);
    let written = |name: &str| hgnc::unmarked(name) == hgnc::unmarked(prefix);
    if written(gene.symbol.as_str()) || typed.eq_ignore_ascii_case(prefix) {
        return Some(change.to_owned());
    }
    let leg = cx.fetch.leg(&hgnc::SPEC, *deadline);
    let started = leg.remaining();
    let names = crate::gene::named_genes(&leg, prefix).and_then(|named| {
        if named.value.is_empty() {
            crate::gene::unmarked_genes(&leg, prefix)
        } else {
            Ok(named.value)
        }
    });
    *deadline = deadline.after_stage(started.saturating_sub(leg.remaining()));
    match names {
        Ok(names) => matches!(names.as_slice(), [(only, _)] if only.hgnc_id == gene.hgnc_id)
            .then(|| change.to_owned()),
        Err(error) => {
            let read = crate::status::source(biomcp_types::Source::Hgnc, leg.finish(), Some(error));
            if let Some(row) = out.sources.iter_mut().find(|s| s.source == read.source) {
                crate::status::retain_source_state(row, &read);
            }
            None
        }
    }
}

/// HGVS writes the first letter of each residue in capitals, with an optional lowercase p.
fn residue_case(change: &str) -> String {
    let mut text = change.to_ascii_lowercase();
    let start = if text.starts_with("p.") { 2 } else { 0 };
    let mut initial = true;
    for (i, c) in change.char_indices().skip(start) {
        if initial && let Some(letter) = text.get_mut(i..=i) {
            letter.make_ascii_uppercase();
        }
        initial = !c.is_ascii_alphabetic();
    }
    text
}

/// A page token already belongs to one registry query, so continuing never widens again.
pub(super) fn widen(
    query: &ResolvedSearch<TrialSearch>,
    gene: Option<&super::TrialGene>,
) -> Widened {
    let mut notices = Vec::new();
    if query.exact_term() || query.next_page().is_some() {
        return Widened {
            query: query.clone(),
            notices,
        };
    }
    let change = gene.and_then(|gene| gene.change.as_deref());
    let variant = query.variant().map(|typed| {
        let term = typed.as_str().trim();
        let bare = change.unwrap_or(term);
        let (mut spellings, advice) = if gene.is_none()
            && let Some((symbol, change)) = VariantSearch::shorthand_fields(term)
            && let Some(forms) = VariantSpellings::of(change, true)
            && !forms.codon.is_empty()
        {
            (None, Some(phrase_notice(typed, symbol, &forms)))
        } else {
            (VariantSpellings::of(bare, gene.is_some()), None)
        };
        let mut expression = variant_terms(bare, spellings.as_ref());
        if change.is_some() {
            let original = variant_terms(term, None);
            expression = format!("({expression} OR {original})");
            let forms = spellings.get_or_insert_with(|| VariantSpellings {
                spellings: vec![bare.to_owned()],
                codon: Vec::new(),
                codon_without_gene: Vec::new(),
            });
            forms.spellings.push(term.to_owned());
        }
        match Text::new(&expression) {
            Ok(terms) => {
                notices.push(advice.unwrap_or_else(|| notice(typed, spellings.as_ref(), true)));
                terms
            }
            Err(_) => typed.clone(),
        }
    });
    let criteria = query.criteria().map(|typed| {
        let Some(spellings) = VariantSpellings::of(typed.as_str(), gene.is_some()) else {
            return typed.clone();
        };
        match Text::new(&spellings.criteria_terms(typed.as_str())) {
            Ok(terms) => {
                notices.push(notice(typed, Some(&spellings), false));
                terms
            }
            Err(_) => typed.clone(),
        }
    });
    Widened {
        query: query.with_variant_terms(variant, criteria),
        notices,
    }
}

fn phrase_notice(typed: &Text, symbol: &str, forms: &VariantSpellings) -> SourceNotice {
    SourceNotice::VariantSearch {
        input: typed.clone(),
        spellings: vec![typed.clone()].into(),
        codon: Box::default(),
        message: format!(
            "Searched general text and eligibility criteria for {typed}. Add --gene {symbol} to search {} and codon forms {}. This changes which trials may match.",
            forms.spellings.join(", "),
            forms.codon.join(", ")
        )
        .into(),
    }
}

fn notice(typed: &Text, spellings: Option<&VariantSpellings>, general: bool) -> SourceNotice {
    let place = if general {
        "general text and eligibility criteria"
    } else {
        "eligibility criteria"
    };
    let exact = if general {
        "--exact-term searches the typed text in general text only."
    } else {
        "--exact-term searches the typed text only."
    };
    let Some(spellings) = spellings else {
        return SourceNotice::VariantSearch {
            input: typed.clone(),
            spellings: vec![typed.clone()].into(),
            codon: Box::default(),
            message: format!(
                "Searched {place} for the typed text; BioMCP knows no other spellings for it. {exact}"
            )
            .into(),
        };
    };
    let mut message = format!("Searched {place} for {}", spellings.spellings.join(", "));
    if !spellings.codon.is_empty() {
        message.push_str(&format!(
            " and codon forms {} (any change at this position; check each trial's allele)",
            spellings.codon.join(", ")
        ));
    }
    if !spellings.codon_without_gene.is_empty() {
        message.push_str(&format!(
            "; add --gene to also search codon forms {}",
            spellings.codon_without_gene.join(", ")
        ));
    }
    message.push_str(&format!(". {exact}"));
    let (spellings_text, codon) = spellings.texts();
    SourceNotice::VariantSearch {
        input: typed.clone(),
        spellings: spellings_text,
        codon,
        message: message.into(),
    }
}

/// Name each returned trial that matched only through a codon form, or that may have when the
/// registry did not answer the check.
pub(super) fn codon_notice(
    sent: &TrialSearch,
    rows: &[biodata::NctId],
    unconfirmed: bool,
    source: &mut SourceOutcome,
) {
    let Some((exact, codon)) = [sent.variant(), sent.criteria()]
        .into_iter()
        .flatten()
        .find_map(|terms| biomcp_types::codon_split(terms.as_str()))
    else {
        return;
    };
    if rows.is_empty() {
        return;
    }
    let ids: Vec<_> = rows.iter().map(ToString::to_string).collect();
    let change = exact
        .iter()
        .find(|value| {
            !value.starts_with("p.") && value.chars().nth(1).is_some_and(|c| c.is_ascii_digit())
        })
        .or(exact.first())
        .map_or("", String::as_str);
    let (codon, ids) = (codon.join(" or "), ids.join(", "));
    let message = if unconfirmed {
        format!(
            "May have matched only by codon form {codon}: {ids}. Their returned text writes no \
             spelling of {change}, and ClinicalTrials.gov did not answer the check of their other \
             fields; check each trial's allele."
        )
    } else {
        format!(
            "Matched only by codon form {codon}: {ids}. ClinicalTrials.gov finds no spelling of \
             {change} in them; check each trial's allele."
        )
    };
    source.notices.push(SourceNotice::RequestGuidance {
        data_date: None,
        message: message.into(),
        retry_after_seconds: None,
    });
}

/// Say the registry searched only the typed text after refusing the widened request.
pub(super) fn retract(source: &mut SourceOutcome) {
    for notice in &mut source.notices {
        if let SourceNotice::VariantSearch {
            input,
            spellings,
            codon,
            message,
        } = notice
        {
            *spellings = vec![input.clone()].into();
            *codon = Box::default();
            *message =
                "ClinicalTrials.gov rejected the widened request; searched the typed text as written."
                    .into();
        }
    }
}
