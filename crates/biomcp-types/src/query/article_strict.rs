//! Plain drug-name eligibility and syntax-preserving `strict_pubmed()` rewriting for article search.
use biodata::Text;

/// Maximum byte length of a free-text positional article query eligible for drug-name lookup.
const MAX_DRUG_TEXT_BYTES: usize = 60;
/// Maximum word count of a free-text positional article query eligible for drug-name lookup.
const MAX_DRUG_TEXT_WORDS: usize = 3;

/// Whether a positional free-text article query looks like a short plain drug name rather than a
/// Boolean, quoted, fielded, or multi-word prose literature query.
pub(super) fn drug_name_candidate(text: &str) -> bool {
    let trimmed = text.trim();
    if trimmed.is_empty() || trimmed.len() > MAX_DRUG_TEXT_BYTES {
        return false;
    }
    if trimmed
        .chars()
        .any(|c| matches!(c, '"' | '(' | ')' | '[' | ']' | '*' | '?' | ':' | ';' | '|'))
    {
        return false;
    }
    let mut words = 0usize;
    for word in trimmed.split_whitespace() {
        words += 1;
        if words > MAX_DRUG_TEXT_WORDS {
            return false;
        }
        if word.eq_ignore_ascii_case("and")
            || word.eq_ignore_ascii_case("or")
            || word.eq_ignore_ascii_case("not")
        {
            return false;
        }
    }
    words > 0
}

/// Build a `[Title/Abstract]` PubMed fallback query without corrupting Boolean operators,
/// quoted phrases, parentheses, or stop words. Brackets outside quotes give `None`: PubMed reads
/// them as a field tag, which covers the words before it and, in `a : b[dp]`, a whole range.
pub(super) fn strict_pubmed_text(inputs: [Option<&str>; 5]) -> Option<Text> {
    let mut clauses: Vec<(String, bool)> = Vec::new();
    for input in inputs.into_iter().flatten() {
        let (rendered, has_or) = rewrite_clause(input)?;
        if !rendered.is_empty() {
            clauses.push((rendered, has_or));
        }
    }
    if clauses.is_empty() {
        return None;
    }
    let multi = clauses.len() > 1;
    let combined = clauses
        .into_iter()
        .map(|(clause, has_or)| {
            if multi && has_or {
                format!("({clause})")
            } else {
                clause
            }
        })
        .collect::<Vec<_>>()
        .join(" AND ");
    Text::new(&combined).ok()
}

fn rewrite_clause(input: &str) -> Option<(String, bool)> {
    let mut pos = 0;
    let parts = read_group(input, &mut pos, false)?;
    skip_ws(input, &mut pos);
    if pos != input.len() {
        return None;
    }
    join_parts(parts)
}

/// One piece of a group, in the order typed.
enum Part {
    Operator(&'static str),
    /// A bare word, already tagged.
    Word(String),
    /// Bare words in parentheses, already tagged.
    Bare(String),
    /// A quoted phrase, or a parenthesised group with an operator or a phrase in it, already
    /// tagged.
    Unit(String),
}

fn read_group(input: &str, pos: &mut usize, in_parens: bool) -> Option<Vec<Part>> {
    let mut parts: Vec<Part> = Vec::new();
    let mut closed = false;
    loop {
        skip_ws(input, pos);
        let Some(ch) = input[*pos..].chars().next() else {
            break;
        };
        match ch {
            ')' => {
                if !in_parens {
                    return None;
                }
                *pos += 1;
                closed = true;
                break;
            }
            '(' => {
                *pos += 1;
                let inner = read_group(input, pos, true)?;
                let bare = inner
                    .iter()
                    .all(|part| matches!(part, Part::Word(_) | Part::Bare(_)));
                let (inner, _) = join_parts(inner)?;
                if inner.is_empty() {
                    return None;
                }
                let group = format!("({inner})");
                parts.push(if bare {
                    Part::Bare(group)
                } else {
                    Part::Unit(group)
                });
            }
            '"' => parts.push(Part::Unit(read_quoted(input, pos)?)),
            '[' | ']' => return None,
            _ => parts.extend(read_unquoted(input, pos)?),
        }
    }
    (closed || !in_parens).then_some(parts)
}

/// A word PubMed reads an operator in, as in `and/or` and `or:`, has no tagged form, so it ends
/// the offer.
fn read_unquoted(input: &str, pos: &mut usize) -> Option<Option<Part>> {
    let start = *pos;
    while let Some(c) = input[*pos..].chars().next() {
        if c.is_whitespace() || matches!(c, '(' | ')' | '"' | '[' | ']') {
            break;
        }
        *pos += c.len_utf8();
    }
    let raw = &input[start..*pos];
    let word = raw.trim_end_matches([',', ';']);
    if word.is_empty() || !word.chars().any(char::is_alphanumeric) {
        Some(None)
    } else if let Some(op) = boolean_operator(word) {
        Some(Some(Part::Operator(op)))
    } else if word
        .split(|c: char| !(c.is_alphanumeric() || matches!(c, '-' | '.')))
        .any(|piece| boolean_operator(piece).is_some())
    {
        None
    } else if is_pubmed_stop_word(word) {
        Some(None)
    } else {
        Some(Some(Part::Word(format!("{word}[Title/Abstract]"))))
    }
}

/// Join the parts as PubMed reads the typed text. PubMed joins bare words that stand side by
/// side before it reads an operator, so `a or b c` is `a OR (b AND c)`, and it reads tagged terms
/// from the left, so a run of words after OR or NOT needs its parentheses. Read from PubMed's
/// own translation of such queries on 2027-01-01. Bare words in parentheses it reads now as
/// words and now as a group once an OR or NOT stands before them, so there they must stand
/// between operators.
fn join_parts(parts: Vec<Part>) -> Option<(String, bool)> {
    let first_or_not = parts
        .iter()
        .position(|part| matches!(part, Part::Operator("OR" | "NOT")));
    let is_operator =
        |part: Option<&Part>| part.is_none_or(|part| matches!(part, Part::Operator(_)));
    for (index, part) in parts.iter().enumerate() {
        if matches!(part, Part::Bare(_))
            && first_or_not.is_some_and(|first| first < index)
            && !(is_operator(parts.get(index - 1)) && is_operator(parts.get(index + 1)))
        {
            return None;
        }
    }
    let mut out: Vec<String> = Vec::new();
    let mut run: Vec<String> = Vec::new();
    let mut has_or = false;
    let mut awaits_operand = false;
    for part in parts {
        if !matches!(part, Part::Word(_) | Part::Bare(_)) {
            push_run(&mut out, &mut run, &mut awaits_operand);
        }
        match part {
            Part::Word(word) | Part::Bare(word) => run.push(word),
            Part::Unit(unit) => push_operand(&mut out, unit, &mut awaits_operand),
            Part::Operator(op) => {
                if out.is_empty() || awaits_operand {
                    return None;
                }
                has_or |= op == "OR";
                out.push(op.to_owned());
                awaits_operand = true;
            }
        }
    }
    push_run(&mut out, &mut run, &mut awaits_operand);
    (!awaits_operand).then(|| (out.join(" "), has_or))
}

fn push_run(out: &mut Vec<String>, run: &mut Vec<String>, awaits_operand: &mut bool) {
    if run.is_empty() {
        return;
    }
    let joined = run.join(" AND ");
    let grouped = run.len() > 1 && matches!(out.last().map(String::as_str), Some("OR" | "NOT"));
    run.clear();
    let operand = if grouped {
        format!("({joined})")
    } else {
        joined
    };
    push_operand(out, operand, awaits_operand);
}

fn push_operand(out: &mut Vec<String>, operand: String, awaits_operand: &mut bool) {
    if !out.is_empty() && !*awaits_operand {
        out.push("AND".to_owned());
    }
    out.push(operand);
    *awaits_operand = false;
}

fn read_quoted(input: &str, pos: &mut usize) -> Option<String> {
    let start = *pos;
    *pos += 1;
    let rest = &input[*pos..];
    let rel_end = rest.find('"')?;
    let inner = &rest[..rel_end];
    *pos += rel_end + 1;
    if inner.trim().is_empty() {
        return None;
    }
    let quoted = &input[start..*pos];
    Some(format!("{quoted}[Title/Abstract]"))
}

/// Whether `input` carries an unquoted PubMed `[field]` tag such as `KRAS[tiab]`,
/// `"HRS-7058"[Title/Abstract]`, or `HRS-7058[bogusfield]`.
///
/// Non-tag brackets — such as radiotracer prefixes (`[18F]FDG`, `[177Lu]Lu-PSMA-617`),
/// chemical ring descriptors (`bicyclo[2.2.1]heptane`), or brackets inside quotes —
/// return `false`.
pub(super) fn has_pubmed_field_tag(input: &str) -> bool {
    let mut pos = 0;
    let mut prev: Option<char> = None;
    while let Some(ch) = input.get(pos..).and_then(|rest| rest.chars().next()) {
        if ch == '"' {
            pos += 1;
            let Some(end) = input.get(pos..).and_then(|rest| rest.find('"')) else {
                return false;
            };
            pos += end + 1;
            prev = Some('"');
            continue;
        }
        if ch == '[' && prev.is_some_and(|c| c.is_alphanumeric() || matches!(c, '"' | ')' | '*')) {
            let mut probe = pos;
            if let Some(tag) = read_bracket_tag(input, &mut probe) {
                let inner = tag.trim_start_matches('[').trim_end_matches(']').trim();
                let after = input.get(probe..).and_then(|rest| rest.chars().next());
                if is_pubmed_field_tag_name(inner)
                    && after.is_none_or(|c| c.is_whitespace() || matches!(c, ')' | ',' | ';'))
                {
                    return true;
                }
                pos = probe;
                prev = Some(']');
                continue;
            }
        }
        pos += ch.len_utf8();
        prev = Some(ch);
    }
    false
}

fn is_pubmed_field_tag_name(inner: &str) -> bool {
    // PubMed's proximity form, `"two words"[tiab:~3]`.
    let name = match inner.rsplit_once(":~") {
        Some((name, distance)) if distance.parse::<u32>().is_ok() => name,
        _ => inner,
    };
    let mut chars = name.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphabetic())
        && chars.all(|c| c.is_ascii_alphabetic() || matches!(c, ' ' | '/' | ':' | '_' | '-'))
}

fn read_bracket_tag(input: &str, pos: &mut usize) -> Option<String> {
    if !input[*pos..].starts_with('[') {
        return None;
    }
    let start = *pos;
    *pos += 1;
    let content_start = *pos;
    while let Some(ch) = input[*pos..].chars().next() {
        match ch {
            '[' => return None,
            ']' => {
                if *pos == content_start {
                    return None;
                }
                *pos += 1;
                return Some(input[start..*pos].to_owned());
            }
            _ => *pos += ch.len_utf8(),
        }
    }
    None
}

fn skip_ws(input: &str, pos: &mut usize) {
    while let Some(ch) = input[*pos..].chars().next() {
        if ch.is_whitespace() {
            *pos += ch.len_utf8();
        } else {
            break;
        }
    }
}

/// PubMed reads `or` and `not` as operators in lower case as in upper case, and in no mixed
/// case: `Or` and `Not` are words it searches. A lower-case `and` it leaves out like a stop word.
/// Read from PubMed's own translation of such queries on 2027-01-01.
fn boolean_operator(word: &str) -> Option<&'static str> {
    let upper = word.to_ascii_uppercase();
    let one_case = word == upper || word == word.to_ascii_lowercase();
    match upper.as_str() {
        "AND" if word == upper => Some("AND"),
        "OR" if one_case => Some("OR"),
        "NOT" if one_case => Some("NOT"),
        _ => None,
    }
}

const PUBMED_STOP_WORDS: &[&str] = &[
    "a", "an", "the", "of", "in", "on", "at", "to", "for", "by", "with", "from", "as", "into",
    "about", "between", "through", "during", "before", "after", "under", "over", "against",
    "among", "within", "without", "and", "nor", "but", "yet", "so", "is", "are", "was", "were",
    "be", "been", "being", "has", "have", "had", "do", "does", "did", "that", "this", "these",
    "those", "it", "its", "their", "they", "which", "who", "where", "when", "why", "how", "than",
    "then", "if", "while", "all", "any", "both", "each", "more", "most", "other", "some", "such",
    "no", "only", "very", "can", "will", "may", "might",
];

fn is_pubmed_stop_word(word: &str) -> bool {
    // Preserve all-caps biomedical acronyms (e.g., ALL, NO, AT, AS, A).
    if word.chars().all(|c| c.is_ascii_uppercase()) {
        return false;
    }
    PUBMED_STOP_WORDS.contains(&word.to_ascii_lowercase().as_str())
}
