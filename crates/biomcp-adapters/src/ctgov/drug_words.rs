//! The trial's own words that tie a drug to a target, such as "KRAS G12C inhibitor".
//!
//! Words count only where the text says of this drug, directly, that it acts on the target: its
//! name and then a statement, "T inhibitor X", or the description of this one intervention. The
//! statement is read word by word from closed lists, so whatever isn't known gives nothing:
//! wrong words are worse than none.
mod by_name;
mod lists;
mod phrase;
mod statement;
use lists::{BETWEEN, CLASS, CLASSES, DESCRIBING};
pub(super) use statement::Named;


/// The letters and digits of a name in lower case: what stays when case, hyphens, spaces and
/// other marks are set aside.
fn letters(text: &str) -> String {
    text.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// One target the search asked for.
struct Target {
    letters: String,
    /// The typed text has several words, so its spelling may have spaces: "KRAS p.G12C".
    spaced: bool,
    /// The typed name holds a dot, so its spelling does too: "CLDN18.2".
    dotted: bool,
}

/// The targets a search's interventions name. "KRAS inhibitor" asks for KRAS.
pub(super) struct Targets(Vec<Target>);

impl Targets {
    pub(super) fn new<'a>(typed: impl Iterator<Item = &'a str>) -> Self {
        Self(
            typed
                // The registry's own syntax names fields, not targets.
                .filter(|text| !biomcp_types::is_registry_expression(text))
                .flat_map(|text| text.split(" OR "))
                .filter_map(|text| {
                    let mut words: Vec<_> = biomcp_types::alphanumeric_words(text).collect();
                    while words.last().is_some_and(|word| {
                        let word = word.to_lowercase();
                        [CLASS, CLASSES, BETWEEN].iter().any(|list| list.contains(&&*word))
                    }) {
                        words.pop();
                    }
                    let letters = letters(&words.concat());
                    (letters.chars().count() > 1).then(|| Target {
                        spaced: words.len() > 1 && text.trim().contains(char::is_whitespace),
                        dotted: text.contains('.'),
                        letters,
                    })
                })
                .collect(),
        )
    }

    /// Whether a name is only one of the targets or a class of drugs: "KRAS G12C", "ACE inhibitor".
    pub(super) fn target_or_class(&self, name: &str) -> bool {
        let read = Read::all(name, self);
        let count = read.tokens.len();
        let class = |word: &str| CLASS.contains(&word) || CLASSES.contains(&word);
        count == 0
            || read.target(0) == Some(count)
            || (class(read.lower(count - 1))
                && read.tokens.iter().all(|token| {
                    let word = token.lower.as_str();
                    class(word)
                        || BETWEEN.contains(&word)
                        || DESCRIBING.contains(&word)
                        || phrase::symbol(token.word)
                }))
    }

    fn named_in(&self, text: &str) -> bool {
        let text = letters(text);
        self.0.iter().any(|target| text.contains(&target.letters))
    }
}

struct Token<'a> {
    start: usize,
    end: usize,
    word: &'a str,
    lower: String,
}

/// One text of a trial. It has no tokens unless it names a target.
pub(super) struct Read<'a> {
    text: &'a str,
    targets: &'a Targets,
    tokens: Vec<Token<'a>>,
}

impl<'a> Read<'a> {
    pub(super) fn new(text: &'a str, targets: &'a Targets) -> Self {
        if targets.named_in(text) {
            Self::all(text, targets)
        } else {
            Self::all("", targets)
        }
    }

    fn all(text: &'a str, targets: &'a Targets) -> Self {
        Self {
            text,
            targets,
            tokens: tokens(text),
        }
    }

    /// What stands between this token and the next.
    fn after(&self, at: usize) -> &'a str {
        let Some(token) = self.tokens.get(at) else {
            return "";
        };
        let next = self.tokens.get(at + 1);
        self.text
            .get(token.end..next.map_or(self.text.len(), |next| next.start))
            .unwrap_or_default()
    }

    fn lower(&self, at: usize) -> &str {
        self.tokens.get(at).map_or("", |token| &token.lower)
    }
}

/// Whether two parts are one name: K-Ras, KRAS-G12C.
fn joined(gap: &str) -> bool {
    matches!(gap, "" | "-" | "‐" | "‑" | "–")
}

fn tokens(text: &str) -> Vec<Token<'_>> {
    let mut end = 0;
    biomcp_types::alphanumeric_words(text)
        .filter_map(|word| {
            let start = end + text.get(end..)?.find(word)?;
            end = start + word.len();
            Some(Token {
                start,
                end,
                word,
                lower: word.to_lowercase(),
            })
        })
        .collect()
}

fn ends_sentence(gap: &str) -> bool {
    gap.contains(['\n', ';', '•'])
        || ['.', '!', '?'].iter().any(|mark| {
            gap.split(*mark)
                .skip(1)
                .any(|rest| rest.starts_with(char::is_whitespace))
        })
}
