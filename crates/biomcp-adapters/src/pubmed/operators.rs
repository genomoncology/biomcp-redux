//! Which operators PubMed read between the typed terms, from its own translation of the query.
//!
//! PubMed expands each typed term into spellings joined by OR and lists that expansion in the
//! reply's translation set. An OR whose sides don't all come from one term's own expansion
//! stands between typed terms, and so does every NOT.
use std::collections::BTreeSet;

#[derive(Clone, Copy, PartialEq)]
enum Operator {
    And,
    Or,
    Not,
}

enum Token {
    Open,
    Close,
    Operator(Operator),
    /// A searched term without its field tag, in lower case with other characters as spaces.
    Leaf {
        name: String,
        quoted: bool,
    },
}

/// The typed terms, by their place in the translation set, whose expansion holds every leaf of a
/// group. `None` is a leaf that says nothing: a date range or a name that no expansion lists.
type Terms = Option<BTreeSet<usize>>;

/// Whether PubMed read an OR, and whether a NOT, between the typed terms.
pub(super) fn read(translation: &str, expansions: &[String]) -> (bool, bool) {
    let sets: Vec<BTreeSet<String>> = expansions
        .iter()
        .map(|expansion| {
            tokens(expansion)
                .into_iter()
                .filter_map(|token| match token {
                    Token::Leaf { name, .. } => Some(name),
                    _ => None,
                })
                .collect()
        })
        .collect();
    let tokens = tokens(translation);
    let mut reader = Reader {
        tokens: &tokens,
        at: 0,
        sets: &sets,
        or: false,
        not: false,
    };
    while reader.at < tokens.len() {
        reader.group();
        // A closing parenthesis without its opening one.
        reader.at += 1;
    }
    (reader.or, reader.not)
}

struct Reader<'a> {
    tokens: &'a [Token],
    at: usize,
    sets: &'a [BTreeSet<String>],
    or: bool,
    not: bool,
}

impl Reader<'_> {
    fn group(&mut self) -> Terms {
        let mut terms = self.operand();
        while let Some(Token::Operator(operator)) = self.tokens.get(self.at) {
            self.at += 1;
            let right = self.operand();
            terms = match (terms, right) {
                (None, other) | (other, None) => other,
                (Some(left), Some(right)) => Some(left.intersection(&right).copied().collect()),
            };
            match operator {
                Operator::Not => self.not = true,
                Operator::Or if terms.as_ref().is_some_and(BTreeSet::is_empty) => self.or = true,
                Operator::Or | Operator::And => {}
            }
        }
        terms
    }

    fn operand(&mut self) -> Terms {
        let token = self.tokens.get(self.at);
        self.at += 1;
        match token {
            Some(Token::Open) => {
                let terms = self.group();
                if matches!(self.tokens.get(self.at), Some(Token::Close)) {
                    self.at += 1;
                }
                terms
            }
            Some(Token::Leaf { name, quoted }) => {
                let terms: BTreeSet<usize> = self
                    .sets
                    .iter()
                    .enumerate()
                    .filter(|(_, set)| set.contains(name))
                    .map(|(at, _)| at)
                    .collect();
                (*quoted || !terms.is_empty()).then_some(terms)
            }
            _ => Some(BTreeSet::new()),
        }
    }
}

fn is_break(c: char) -> bool {
    c.is_whitespace() || matches!(c, '(' | ')' | '"' | '[')
}

fn operator(word: &str) -> Option<Operator> {
    match word {
        "AND" => Some(Operator::And),
        "OR" => Some(Operator::Or),
        "NOT" => Some(Operator::Not),
        _ => None,
    }
}

fn tokens(text: &str) -> Vec<Token> {
    let mut out = Vec::new();
    let mut rest = text;
    loop {
        rest = rest.trim_start();
        let Some(first) = rest.chars().next() else {
            break;
        };
        if matches!(first, '(' | ')') {
            out.push(if first == '(' {
                Token::Open
            } else {
                Token::Close
            });
            rest = &rest[1..];
            continue;
        }
        let word = &rest[..rest.find(is_break).unwrap_or(rest.len())];
        if let Some(operator) = operator(word) {
            out.push(Token::Operator(operator));
            rest = &rest[word.len()..];
            continue;
        }
        let quoted = first == '"';
        let mut end = if quoted {
            rest[1..].find('"').map_or(rest.len(), |at| at + 2)
        } else {
            leaf_end(rest)
        };
        let name = rest[..end]
            .to_lowercase()
            .split(|c: char| !c.is_alphanumeric())
            .filter(|piece| !piece.is_empty())
            .collect::<Vec<_>>()
            .join(" ");
        if rest[end..].starts_with('[') {
            end = rest[end..].find(']').map_or(rest.len(), |at| end + at + 1);
        }
        out.push(Token::Leaf { name, quoted });
        rest = &rest[end..];
    }
    out
}

/// An unquoted term runs to its field tag, as `the, is[Author]` does, or to the next operator.
fn leaf_end(rest: &str) -> usize {
    for (at, c) in rest.char_indices() {
        if matches!(c, '(' | ')' | '"' | '[') {
            return at;
        }
        if c.is_whitespace() {
            let next = rest[at..].trim_start();
            let word = &next[..next.find(is_break).unwrap_or(next.len())];
            if operator(word).is_some() {
                return at;
            }
        }
    }
    rest.len()
}
