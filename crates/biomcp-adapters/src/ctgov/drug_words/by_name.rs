//! Whether a drug's own name says that it is a drug against a target: "KRAS peptide vaccine",
//! "anti-EGFR CAR-T". The target alone doesn't say so: ALK is also a maker of allergy tablets,
//! and MET is short for metformin.
use super::{
    Read, joined,
    lists::{BETWEEN, CLASS, CLASSES, DESCRIBING, VERB, doubtful},
    phrase::{CLASS_REACH, symbol},
};

/// More classes that names use.
const NAMED_CLASS: &[&str] = &["cart", "nanovaccine"];
/// What else may stand between a target and a class in a name: "KRAS mutation inhibitor".
const NAMED_BETWEEN: &[&str] = &["mutation", "mutated", "neoantigen"];
/// "HER2-specific T cells", "HER2-targeted therapy": the second word counts after the first.
const AIMED: &[&str] = &["specific", "targeted", "targeting", "directed"];
const AIMED_AT: &[&str] = &["t", "cell", "cells", "therapy"];
/// Never a drug under test: a control, or a test and what it is done with.
const NO_DRUG: &[&str] = &[
    "placebo", "control", "controls", "comparator", "sham", "suspending", "non", "blood", "serum",
    "plasma", "sample", "samples", "test", "tests", "testing", "assay", "assays", "elisa",
    "screening", "detection", "detecting", "detect", "analysis", "typing", "genotyping",
    "diagnostic", "diagnosis", "measurement", "imaging", "pet", "scan", "tracer", "probe",
    "labeled", "labelled",
];
/// Before the target, these make a phrase and not a name: "the end of anti-PD-1 therapy".
const PHRASE: &[&str] = &[
    "the", "from", "of", "in", "by", "to", "on", "at", "for", "is", "were",
];
/// Always between two drugs.
const JOINS: [char; 5] = ['+', '&', '、', '＋', '±'];
/// Between two drugs, or between a drug and what is said of it.
const PAUSES: [char; 4] = [',', ';', '；', '，'];
/// What may follow a pause and be no second drug, beside the words that describe one.
const FORMS: &[&str] = &[
    "oral", "orally", "topical", "injection", "infusion", "intravenous", "intravenously",
    "subcutaneous", "intramuscular", "intravitreal", "tablet", "tablets", "capsule", "capsules",
];
const TWO_DRUGS: &[&str] = &[
    "or", "with", "plus", "versus", "vs", "cohort", "group",
];
/// Two of these apart from each other name two drugs.
const MOLECULE: &[&str] = &[
    "inhibitor", "inhibitors", "antibody", "antibodies", "blocker", "blockers", "degrader",
    "degraders", "antagonist", "antagonists", "tki", "tkis",
];

impl Read<'_> {
    pub(in crate::ctgov) fn names_drug_against(&self) -> bool {
        let no_drug = |word: &str| doubtful(word) || NO_DRUG.contains(&word);
        !self.tokens.iter().any(|token| no_drug(&token.lower))
            && !self.names_two_drugs()
            && (0..self.tokens.len())
                .take_while(|&at| !PHRASE.contains(&self.lower(at)))
                .any(|at| self.against(at))
    }

    fn names_two_drugs(&self) -> bool {
        let molecules: Vec<_> = (0..self.tokens.len())
            .filter(|&at| MOLECULE.contains(&self.lower(at)))
            .collect();
        self.text.contains(JOINS)
            || (0..self.tokens.len()).any(|at| self.joins_second_drug(at))
            || (self.tokens.iter()).any(|token| {
                TWO_DRUGS.contains(&&*token.lower) || token.lower.starts_with("combi")
            })
            || molecules.windows(2).any(|pair| matches!(pair, [a, b] if b - a > 1))
            // "PD-1/CTLA-4 antibody" is one drug, "endostar/PD-1 inhibitor" is two.
            || (1..self.tokens.len()).any(|at| {
                self.after(at - 1).contains('/') && (self.whole_drug(at - 1) || self.whole_drug(at))
            })
    }

    /// Whether an "and" here, or a pause after this word, brings in a second drug.
    fn joins_second_drug(&self, at: usize) -> bool {
        let describes = |at: usize| {
            let word = self.lower(at);
            DESCRIBING.contains(&word) || BETWEEN.contains(&word)
        };
        if self.lower(at) == "and" {
            // "potent and selective"
            let described = at > 0 && describes(at - 1) && describes(at + 1);
            return !((described && self.lower(at + 1) != "anti") || self.one_list(at, at + 1));
        }
        let gap = self.after(at);
        let next = at + 1;
        if !gap.contains(PAUSES) || next == self.tokens.len() {
            return false;
        }
        let pauses = |at: &usize| self.after(*at).contains(PAUSES);
        let start = (0..at).rev().find(pauses).map_or(0, |before| before + 1);
        let end = (next..self.tokens.len()).find(pauses).map_or(self.tokens.len(), |last| last + 1);
        // "Autologous, engineered T cells"
        let described = describes(at) && describes(next);
        // "...; oral"
        let form = (next..end).all(|at| describes(at) || FORMS.contains(&self.lower(at)));
        // "HLX10, an anti-PD-1 antibody", "ARRY-380, HER2 inhibitor", but not "anlotinib, PD-1 inhibitor"
        let told = !gap.contains([';', '；'])
            && (matches!(self.lower(next), "a" | "an") || self.code(start..next))
            && (next..end).any(|at| self.against(at));
        !(described || form || told || self.one_list(next, next))
    }

    /// Whether the targets before and after a join are both those of one drug: "CD19 and CD22
    /// targeted CAR-T cells", "targeting PD-1 and VEGF". "SOX and PD-1 antibody" are two drugs.
    fn one_list(&self, join: usize, next: usize) -> bool {
        let target = |at: &usize| !self.plain(*at) && !class(self.lower(*at)) && *at < self.tokens.len();
        let start = (0..join).rev().take_while(target).last();
        let first = next + usize::from(self.lower(next) == "anti");
        let end = first + (first..self.tokens.len()).take_while(target).count();
        let Some(start) = start.filter(|_| end > first) else {
            return false;
        };
        let before = start.checked_sub(1).map_or("", |at| self.lower(at));
        let leads = VERB.contains(&before) || matches!(before, "against" | "expressing");
        let cell = (end..end + 3).any(|at| matches!(self.lower(at), "car" | "cart" | "bispecific"));
        !class(before) && (leads || cell)
    }

    /// A trial code, such as ARRY-334543.
    fn code(&self, name: std::ops::Range<usize>) -> bool {
        let digit = |at: usize| self.lower(at).contains(|c: char| c.is_ascii_digit());
        name.clone().any(digit) && name.into_iter().all(|at| !self.plain(at))
    }

    fn whole_drug(&self, at: usize) -> bool {
        let word = self.lower(at);
        class(word) || (word.len() > 4 && self.plain(at))
    }

    /// Whether the name ties the target that starts here, or after "anti" here, to a drug.
    fn against(&self, at: usize) -> bool {
        let word = self.lower(at);
        let coded = at > 0 && joined(self.after(at - 1)) && !self.plain(at - 1);
        if word == "anti" && self.near(at) {
            // "ADG126-anti PD1" is ADG126 beside a second drug.
            return !coded
                && self
                    .targets_here(at + 1)
                    .is_some_and(|end| self.class_after(end, coded).unwrap_or_else(|| self.ends(end)));
        }
        ((VERB.contains(&word) || word == "against") && self.towards(at + 1).is_some())
            || self
                .targets_here(at)
                .is_some_and(|end| self.class_after(end, coded) == Some(true))
    }

    /// Whether the class after a target makes a drug against it; none if no class follows.
    fn class_after(&self, end: usize, coded: bool) -> Option<bool> {
        let mut aimed = false;
        for at in end..end + CLASS_REACH {
            if !self.near(at - 1) {
                return None;
            }
            let word = self.lower(at);
            if class(word) || (aimed && AIMED_AT.contains(&word)) {
                // In "CD19-PD1-CART" the target can be any part of the cell.
                let part = coded && matches!(word, "car" | "cart");
                return Some(!part && self.ends(at + 1));
            }
            aimed |= AIMED.contains(&word);
            if !(BETWEEN.contains(&word) || NAMED_BETWEEN.contains(&word)) {
                return None;
            }
        }
        None
    }

    /// Whether no word hangs on: an "antibody-activated" cell is not the antibody.
    fn ends(&self, end: usize) -> bool {
        let word = self.lower(end);
        matches!(self.after(end - 1), "" | " ")
            || !joined(self.after(end - 1))
            || !self.plain(end)
            || class(word)
            || BETWEEN.contains(&word)
            || AIMED_AT.contains(&word)
            || word == "conjugate"
    }

    fn near(&self, at: usize) -> bool {
        joined(self.after(at)) || self.after(at) == " "
    }

    /// A word that is neither a code nor a gene.
    fn plain(&self, at: usize) -> bool {
        self.tokens
            .get(at)
            .is_some_and(|token| !symbol(token.word))
    }
}

fn class(word: &str) -> bool {
    [CLASS, CLASSES, NAMED_CLASS]
        .iter()
        .any(|list| list.contains(&word))
}
