//! Find the place where a trial says directly what one of its drugs acts on.
use super::{
    Read, Targets, ends_sentence, joined, letters,
    lists::{self, GOES_ON, VERB},
};
use std::ops::Range;

/// The longest words a row carries, in characters.
const LONGEST: usize = 120;
/// Most tokens of a statement before the drug's name: "KRAS G12C inhibitor X".
const BEFORE_NAME: usize = 10;

/// What one trial calls a drug, and the trial's other interventions.
pub(in crate::ctgov) struct Named<'a> {
    pub(in crate::ctgov) name: &'a str,
    pub(in crate::ctgov) partners: &'a [&'a str],
}

impl<'a> Named<'a> {
    /// The trial's words about this drug and the place they come from, the best place first: its
    /// description, the titles and the summary, then the name itself, as in "X (T inhibitor)".
    pub(in crate::ctgov) fn words(
        &self,
        description: &'a str,
        prose: &[Read<'a>; 3],
        targets: &'a Targets,
    ) -> Option<(usize, &'a str)> {
        let bare = without_brackets(self.name);
        if lists::several(&bare) || targets.target_or_class(&bare) {
            return None;
        }
        // Other names don't count: trials register a partner, a class or a target there.
        let names = [self.name, bare.trim()];
        std::iter::once(Read::new(description, targets).described(&names, self.partners))
            .chain(prose.iter().map(|text| text.beside(&names)))
            .chain(std::iter::once_with(|| {
                Read::new(self.name, targets).beside(&[bare.trim()])
            }))
            .enumerate()
            .find_map(|(place, words)| Some((place, words?)))
    }
}

/// "Sotorasib (AMG 510)" is Sotorasib.
fn without_brackets(name: &str) -> String {
    let mut open = 0_usize;
    name.chars()
        .filter(|c| {
            open += usize::from(*c == '(');
            let outside = open == 0;
            open = open.saturating_sub(usize::from(*c == ')'));
            outside
        })
        .collect()
}

impl<'a> Read<'a> {
    /// The statement that opens the drug's own description, or a sentence of it that starts with
    /// the drug's name. A description that names another drug of the trial gives nothing.
    fn described(&self, names: &[&str], partners: &[&str]) -> Option<&'a str> {
        if self.tokens.is_empty() || !self.named(partners).is_empty() {
            return None;
        }
        let opening = usize::from(self.article(0));
        self.said(opening)
            .filter(|end| self.certain(0) && self.goes_on(*end) && self.alone(*end, names))
            .and_then(|end| self.cut(opening..end))
            .or_else(|| {
                self.named(names)
                    .into_iter()
                    .filter(|name| self.sentence(name.start).start == name.start)
                    .find_map(|name| self.stated(&name, true))
            })
    }

    /// A statement in a title or summary right beside the drug's own name.
    fn beside(&self, names: &[&str]) -> Option<&'a str> {
        self.named(names)
            .iter()
            .find_map(|name| self.stated(name, false).or_else(|| self.before(name)))
    }

    /// "X is a T inhibitor", "X, a T inhibitor", "X (T inhibitor)", "X (Y), a T inhibitor". A
    /// description can also open with "X: T inhibitor".
    fn stated(&self, name: &Range<usize>, opening: bool) -> Option<&'a str> {
        if !self.certain(name.start) {
            return None;
        }
        let (mut at, mut gap) = (name.end, self.after(name.end - 1));
        if gap.trim() == "(" {
            let inside = self.said(at + usize::from(self.article(at)));
            if let Some(end) = inside.filter(|end| self.after(end - 1).starts_with(')')) {
                return self.cut(name.start..end);
            }
            let close = (at..at + 8).find(|&at| self.after(at).contains(')'))?;
            at = close + 1;
            gap = self.after(close).split_once(')')?.1;
        }
        let word = self.lower(at);
        let mut loose = false;
        let start = if gap == " " && word == "is" && self.article(at + 1) {
            at + 2
        } else if gap == " " && VERB.contains(&word) {
            at
        } else if matches!(gap, ", " | " - " | " – " | ": ") && self.article(at) {
            at + 1
        } else if gap == ", "
            && matches!(word, "which" | "that")
            && self.lower(at + 1) == "is"
            && self.article(at + 2)
        {
            at + 3
        } else if opening && matches!(gap, ", " | " - " | " – " | ": " | " ") {
            loose = true;
            at
        } else {
            return None;
        };
        let end = self
            .said(start)
            .filter(|end| self.goes_on(*end) && (!loose || self.alone(*end, &[])))?;
        self.cut(name.start..end)
    }

    /// "KRAS G12C inhibitor X", "pan-KRAS inhibitor X".
    fn before(&self, name: &Range<usize>) -> Option<&'a str> {
        let beside = name.start > 0 && self.after(name.start - 1) == " ";
        if !beside || !self.certain(name.start) || !self.goes_on(name.end) {
            return None;
        }
        (name.start.saturating_sub(BEFORE_NAME)..name.start)
            .filter(|&at| {
                at == 0
                    || (matches!(self.after(at - 1), " ") || ends_sentence(self.after(at - 1)))
                        && !matches!(self.lower(at - 1), "non" | "anti" | "post" | "pre" | "and")
            })
            .find(|&at| {
                let prefix = matches!(self.lower(at), "pan" | "anti" | "c")
                    && (joined(self.after(at)) || self.after(at) == " ");
                self.class(at + usize::from(prefix)) == Some(name.start)
            })
            .and_then(|at| self.cut(at..name.end))
    }

    /// Whether a description's opening statement is all it says of any drug. "PD-1 antibody is
    /// given every three weeks, and GM-CSF ..." describes neither.
    fn alone(&self, end: usize, names: &[&str]) -> bool {
        let second = |word: &str| lists::SECOND_DRUG.contains(&word) || word.starts_with("combin");
        let told = self.after(end - 1) == " " && matches!(self.lower(end), "is" | "has");
        !(told || (end..self.sentence(end - 1).end).any(|at| second(self.lower(at))))
            && self.named(names).iter().all(|name| {
                name.start < end || (name.start == end && self.after(end - 1).trim() == "(")
            })
    }

    /// Whether nothing in the sentence can turn the statement round.
    fn certain(&self, at: usize) -> bool {
        !self
            .sentence(at)
            .any(|at| lists::doubtful(self.lower(at)))
    }

    /// Whether the statement is over here, or goes on without being taken back.
    fn goes_on(&self, end: usize) -> bool {
        let gap = self.after(end - 1);
        end >= self.tokens.len()
            || gap.contains('\n')
            || gap
                .trim_start()
                .starts_with(['.', ',', ';', ':', '(', ')'])
            || (gap == " " && GOES_ON.contains(&self.lower(end)))
    }

    fn sentence(&self, at: usize) -> Range<usize> {
        let start = (0..at)
            .rev()
            .find(|&before| ends_sentence(self.after(before)))
            .map_or(0, |before| before + 1);
        let end = (at..self.tokens.len()).find(|&at| ends_sentence(self.after(at)));
        start..end.map_or(self.tokens.len(), |last| last + 1)
    }

    fn article(&self, at: usize) -> bool {
        matches!(self.lower(at), "a" | "an" | "the")
    }

    /// Where any of these names stands, apart from case, hyphens, spaces and brackets.
    fn named(&self, names: &[&str]) -> Vec<Range<usize>> {
        let mut found = Vec::new();
        for name in names {
            let name = letters(name);
            if name.chars().count() < 3 {
                continue;
            }
            for start in 0..self.tokens.len() {
                let mut rest = name.as_str();
                for at in start..self.tokens.len() {
                    let joined = at == start
                        || (self.after(at - 1).chars())
                            .all(|c| c.is_whitespace() || "-‐‑–®™'().".contains(c));
                    let Some(left) = rest.strip_prefix(self.lower(at)).filter(|_| joined) else {
                        break;
                    };
                    rest = left;
                    if rest.is_empty() {
                        found.push(start..at + 1);
                        break;
                    }
                }
            }
        }
        found
    }

    /// The text of these tokens, unless it is too long or leaves a bracket open.
    fn cut(&self, tokens: Range<usize>) -> Option<&'a str> {
        let start = self.tokens.get(tokens.start)?.start;
        let mut end = self.tokens.get(tokens.end.checked_sub(1)?)?.end;
        let open = |text: &str| text.matches('(').count();
        let closed = |text: &str| text.matches(')').count();
        let text = self.text.get(start..end)?;
        if open(text) > closed(text) && self.text.get(end..)?.starts_with(')') {
            end += 1;
        }
        self.text
            .get(start..end)
            .filter(|text| text.chars().count() <= LONGEST && open(text) == closed(text))
    }
}
