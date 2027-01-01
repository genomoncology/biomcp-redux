//! Ask for products together only when the source attests every whole ingredient.
mod fda;
use super::resolve;
use biomcp_fetch::{Leg, LegReport, RequestError};
use biomcp_types::{DrugSearch, SourceOutcome, SourceState};
use std::collections::BTreeSet;

#[derive(Default)]
pub(super) struct Combination {
    pub parts: Vec<String>,
    extra: BTreeSet<String>,
    forms: BTreeSet<String>,
}

/// The native page when the ingredient search succeeded, otherwise the reason
/// to keep the original name, indication and alias search.
pub(super) struct Attempt<T> {
    pub page: Option<T>,
    pub combined: Option<Combination>,
    pub error: Option<RequestError>,
    fallback: bool,
    probe: Option<LegReport>,
}

impl<T> Attempt<T> {
    pub(super) fn ordinary() -> Self {
        Self {
            page: None,
            combined: None,
            error: None,
            fallback: false,
            probe: None,
        }
    }

    pub(super) fn search(
        leg: &Leg<'_>,
        query: &DrugSearch,
        fetch: impl FnOnce(String) -> (T, bool),
    ) -> Self {
        let mut attempt = Self::ordinary();
        let Some(candidate) = Combination::candidate(query) else {
            return attempt;
        };
        attempt.fallback = explicit(query);
        match candidate.selector(leg, &mut attempt.fallback) {
            Err(error) => attempt.error = Some(error),
            Ok(None) => (),
            Ok(Some((combined, selector))) => {
                let (page, empty) = fetch(selector);
                attempt.fallback = empty;
                if !empty {
                    attempt.page = Some(page);
                    attempt.combined = Some(combined);
                }
            }
        }
        if attempt.page.is_none() {
            // The fallback page has its own dataset date and retrieval receipts.
            attempt.probe = Some(leg.take_report());
        }
        attempt
    }

    /// Check separators only after the original Drugs@FDA query returned no matches.
    pub(super) fn separated(&mut self, leg: &Leg<'_>, query: &DrugSearch) -> Option<String> {
        let typed = query.query()?.as_str();
        if self.error.is_some() || !typed.contains([';', '-']) {
            return None;
        }
        let words = typed.replace([';', '-'], " ");
        let candidate = Combination::candidate_for(query, &words)?;
        self.fallback |= typed.contains(';');
        match candidate.selector(leg, &mut self.fallback) {
            Ok(Some((combined, selector))) => {
                self.fallback = false;
                self.combined = Some(combined);
                Some(selector)
            }
            Ok(None) => None,
            Err(error) => {
                self.error = Some(error);
                None
            }
        }
    }

    pub(super) fn finish(&mut self, leg: Leg<'_>) -> LegReport {
        let mut report = leg.finish();
        if let Some(probe) = self.probe.take() {
            report.cache_problems.extend(probe.cache_problems);
            report.failures.extend(probe.failures);
            if probe.stale {
                report.stale = true;
                report.saved_after = report.saved_after.or(probe.saved_after);
                report.data_notices.extend(probe.data_notices);
                report.copies.extend(probe.copies);
                report.replies.extend(probe.replies);
            }
        }
        report
    }

    pub(super) fn explain(&self, out: &mut crate::Outcome) {
        let Some(source) = out.sources.first_mut() else {
            return;
        };
        if !matches!(source.state, SourceState::Ok | SourceState::Stale) {
            if self.error.is_some() {
                source.guide("Could not check the ingredients together.");
            }
            return;
        }
        if self.error.is_some() {
            let at = format!("/sources/0/notices/{}", source.notices.len())
                .parse()
                .unwrap_or_else(|_| biodata::text!("/sources"));
            source.guide("Could not check the ingredients together. Searched the text as typed.");
            let provider = source.source;
            crate::status::unread(out, at, provider);
        } else if self.fallback {
            let notice = source.notices.len();
            fallback(source);
            if matches!(&out.body, biomcp_types::ReplyData::DrugFdaPage { body: Some(page), .. } if page.total == 0)
            {
                super::search_names::unfinished(out, biomcp_types::Source::Drugsfda, 0, notice);
            }
        }
    }
}

pub(super) fn explicit(query: &DrugSearch) -> bool {
    query
        .query()
        .is_some_and(|q| q.as_str().contains(['/', '+']))
}

pub(super) fn fallback(source: &mut SourceOutcome) {
    source.guide("Could not match the ingredients together. Searched the text as typed.");
}

pub(super) fn split(text: &str) -> Vec<String> {
    resolve::split(
        &text
            .replace('+', " + ")
            .replace(',', ", ")
            .replace("||", "/"),
    )
}

impl Combination {
    pub(super) fn candidate(query: &DrugSearch) -> Option<Self> {
        Self::candidate_for(query, query.query()?.as_str())
    }

    fn candidate_for(query: &DrugSearch, text: &str) -> Option<Self> {
        if query.exact_term() || query.name_snapshot().is_some() {
            return None;
        }
        let parts = split(text);
        let candidate = Self {
            parts,
            ..Self::default()
        };
        let words = candidate.words();
        (words
            .iter()
            .filter(|p| p.chars().any(char::is_alphabetic))
            .count()
            >= 2)
            .then_some(candidate)
    }

    pub(super) fn words(&self) -> Vec<String> {
        let mut words: Vec<_> = self
            .parts
            .iter()
            .flat_map(|p| p.split_whitespace())
            .map(str::to_owned)
            .collect();
        words.sort();
        words.dedup();
        words
    }

    pub(super) fn confirmed(&self, own: impl Fn(&str) -> bool) -> Option<Self> {
        let mut parts = Vec::new();
        for part in &self.parts {
            let words = part.split_whitespace().collect::<Vec<_>>();
            parts.extend(resolve::run_of_names(&words, &own)?);
        }
        parts.sort();
        parts.dedup();
        (parts.len() > 1).then_some(Self {
            parts,
            ..Self::default()
        })
    }

    pub(super) fn guide(&self, source: &mut SourceOutcome, extra: &[String]) {
        let mut message = format!(
            "Searched for all ingredients together: {}.",
            resolve::listed(&self.parts)
        );
        if extra.is_empty() {
            message.push_str(" The total may include products with additional ingredients.");
        } else {
            message.push_str(&format!(
                " {} of the rows shown here {} additional ingredients ({}).",
                extra.len(),
                if extra.len() == 1 { "has" } else { "have" },
                extra.join(", ")
            ));
        }
        source.guide(message);
        if !self.forms.is_empty() {
            source.guide(format!(
                "Included FDA ingredient names beginning with the requested words: {}.",
                self.forms.iter().cloned().collect::<Vec<_>>().join(", ")
            ));
        }
    }

    pub(super) fn has_extra(&self, cell: &str) -> bool {
        self.extra.contains(&cell.to_lowercase())
    }
}
