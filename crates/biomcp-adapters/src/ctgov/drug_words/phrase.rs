//! Read a statement that something acts on a target, word by word. Every word has to be on a
//! list or to name a target; each reader returns the token after what it read.
use super::{
    Read, Target, joined, letters,
    lists::{BETWEEN, CLASS, CLASSES, DESCRIBING, OF, TOWARDS, VERB},
};

/// Most tokens between a target and the class after it, and most that only describe the drug.
pub(super) const CLASS_REACH: usize = 7;
const DESCRIBING_REACH: usize = 14;

impl Read<'_> {
    /// "potent, selective KRAS G12C inhibitor", "inhibitor of c-Met", "targets KRAS G12D".
    pub(super) fn said(&self, start: usize) -> Option<usize> {
        for at in start..self.tokens.len().min(start + DESCRIBING_REACH) {
            if at > start && !(joined(self.after(at - 1)) || matches!(self.after(at - 1), " " | ", "))
            {
                return None;
            }
            if let Some(end) = self.class(at) {
                return Some(end);
            }
            let word = self.lower(at);
            if VERB.contains(&word) && (at == start || self.lower(at - 1) == "that") {
                return self.towards(at + 1);
            }
            if CLASS.contains(&word) {
                return self.of(at);
            }
            if !DESCRIBING.contains(&word) {
                return None;
            }
        }
        None
    }

    /// "KRAS G12C inhibitor", "KIT/PDGFRA kinase inhibitor", "KRAS G12C(ON) inhibitor".
    pub(super) fn class(&self, start: usize) -> Option<usize> {
        let target = self.targets_here(start)?;
        let mut at = target;
        // The form of the protein that the drug binds.
        if matches!(self.after(at - 1), "(" | " (") && matches!(self.lower(at), "on" | "off") {
            while matches!(self.lower(at), "on" | "off") {
                at += 1;
            }
            if self.after(at - 1) != ") " {
                return None;
            }
        } else if !joined(self.after(at - 1)) && self.after(at - 1) != " " {
            return None;
        }
        while at - target < CLASS_REACH {
            if CLASS.contains(&self.lower(at)) {
                while matches!(self.after(at), " " | "-")
                    && (CLASS.contains(&self.lower(at + 1))
                        || matches!(self.lower(at + 1), "drug" | "t" | "cell" | "cells"))
                {
                    at += 1;
                }
                return Some(at + 1);
            }
            let on = joined(self.after(at)) || self.after(at) == " ";
            if !on || !BETWEEN.contains(&self.lower(at)) {
                return None;
            }
            at += 1;
        }
        None
    }

    /// "inhibitor of KRAS G12D", "TCR-T cell targeting KRAS G12V mutation".
    fn of(&self, class: usize) -> Option<usize> {
        let mut at = class;
        while matches!(self.after(at), " " | "-")
            && matches!(
                self.lower(at + 1),
                "t" | "cell" | "cells" | "drug" | "conjugate"
            )
        {
            at += 1;
        }
        if self.after(at) != " " {
            return None;
        }
        if OF.contains(&self.lower(at + 1)) {
            self.towards(at + 2)
        } else if self.lower(at + 1) == "that" && VERB.contains(&self.lower(at + 2)) {
            self.towards(at + 3)
        } else {
            None
        }
    }

    /// The targets after a verb, with the words that lead to them.
    pub(super) fn towards(&self, start: usize) -> Option<usize> {
        let mut at = start;
        while TOWARDS.contains(&self.lower(at)) && self.after(at - 1) == " " {
            at += 1;
        }
        if self.after(at - 1) != " " {
            return None;
        }
        let end = self.targets_here(at)?;
        let mutation = self.after(end - 1) == " "
            && matches!(
                self.lower(end),
                "mutation" | "mutations" | "mutant" | "protein"
            );
        Some(end + usize::from(mutation))
    }

    /// One target or a list with ours in it: "KIT/PDGFRA", "VEGFR2, PDGFR and c-Kit".
    pub(super) fn targets_here(&self, start: usize) -> Option<usize> {
        let (mut at, mut ours, mut last) = (start, false, None);
        while at < self.tokens.len() {
            let c = self.lower(at) == "c" && joined(self.after(at));
            at += usize::from(c);
            if let Some(end) = self.target(at) {
                ours = true;
                at = end;
            } else if self.other_target(at, c) {
                at += 1;
                while joined(self.after(at - 1)) && self.other_target(at, false) {
                    at += 1;
                }
            } else {
                break;
            }
            last = Some(at);
            let gap = self.after(at - 1);
            if self.lower(at) == "and" && matches!(gap, " " | ", ") {
                at += 1;
            } else if !matches!(gap, "/" | ", " | " / ") {
                break;
            }
        }
        last.filter(|_| ours)
    }

    fn other_target(&self, at: usize, after_c: bool) -> bool {
        self.tokens.get(at).is_some_and(|token| {
            let word = token.lower.as_str();
            (after_c || symbol(token.word))
                && word != "a"
                && !CLASS.contains(&word)
                && !CLASSES.contains(&word)
        })
    }

    /// Our target and the changes named with it: KRAS, K-Ras, KRAS p.G12C, c-Met.
    pub(super) fn target(&self, start: usize) -> Option<usize> {
        let targets = self.targets.0.iter();
        let mut end = targets
            .filter_map(|target| self.spelled(start, target))
            .next()?;
        while let Some(token) = self.tokens.get(end) {
            let gap = self.after(end - 1);
            let named = change(token.word)
                && (matches!(gap, " " | "-" | "(" | " (" | "/" | "^" | " ^")
                    || (self.lower(end - 1) == "p" && gap == "."));
            // "KRAS G12C/D"
            let letter = gap == "/" && matches!(token.word.as_bytes(), [b'A'..=b'Z']);
            if !named && !letter {
                break;
            }
            end += 1;
        }
        // ALK-5, HLA-A2 and VEGF-R2 are something else.
        let next = self.lower(end);
        let other = joined(self.after(end - 1))
            && symbol(self.word(end))
            && !(CLASS.contains(&next) || CLASSES.contains(&next) || next == "cart");
        (!other).then_some(end)
    }

    /// A gene name can be a word too (kit, met), so all lower case counts only after "c-".
    fn spelled(&self, start: usize, target: &Target) -> Option<usize> {
        let mut raw = String::new();
        for at in start..self.tokens.len() {
            let gap = if at > start { self.after(at - 1) } else { "" };
            if !(joined(gap)
                || (target.spaced && matches!(gap, " " | "(" | " ("))
                || (target.dotted && gap == "."))
            {
                return None;
            }
            raw.push_str(self.word(at));
            if raw.len() > target.letters.len() + 8 {
                return None;
            }
            let after_c = start > 0 && self.lower(start - 1) == "c";
            let found = ["", "m", "pan", "c"].iter().any(|prefix| {
                raw.strip_prefix(prefix).is_some_and(|name| {
                    (prefix.is_empty() || name.starts_with(char::is_uppercase))
                        && spells(name, target, after_c)
                })
            });
            if found {
                return Some(at + 1);
            }
        }
        None
    }

    fn word(&self, at: usize) -> &str {
        self.tokens.get(at).map_or("", |token| token.word)
    }
}

fn spells(name: &str, target: &Target, after_c: bool) -> bool {
    let count = target.letters.chars().count();
    let own: String = name.chars().take(count).collect();
    let rest: String = name.chars().skip(count).collect();
    letters(&own) == target.letters
        && (rest.is_empty() || (rest.len() > 1 && change(&rest)))
        && (after_c || own.chars().any(char::is_uppercase))
}

/// A change of a protein, such as G12C, or G12; "p" opens one. R2 in VEGFR2 is none.
fn change(word: &str) -> bool {
    let mut chars = word.chars();
    if word == "p" {
        return true;
    }
    if !chars.next().is_some_and(|c| c.is_ascii_uppercase()) {
        return false;
    }
    let rest = chars.as_str();
    let letters = rest.trim_start_matches(|c: char| c.is_ascii_digit());
    letters.len() + 1 < rest.len()
        && letters.len() <= 3
        && letters.chars().all(|c| c.is_ascii_uppercase())
}

/// Whether a word looks like another target's symbol, or a part of one: PDGFRA, VEGFR2, 3, α.
pub(super) fn symbol(word: &str) -> bool {
    if word.is_empty() {
        return false;
    }
    let capitals = word.chars().filter(|c| c.is_uppercase()).count();
    word.chars().count() == 1
        || capitals > 1
        || word.chars().all(|c| c.is_ascii_digit())
        || (capitals > 0 && word.contains(|c: char| c.is_ascii_digit()))
}
