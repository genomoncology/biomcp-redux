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
    let result = rewrite_group(input, &mut pos, false)?;
    skip_ws(input, &mut pos);
    (pos == input.len()).then_some(result)
}

fn rewrite_group(input: &str, pos: &mut usize, in_parens: bool) -> Option<(String, bool)> {
    let mut parts: Vec<String> = Vec::new();
    let mut pending_op: Option<&'static str> = None;
    let mut has_operand = false;
    let mut has_top_level_or = false;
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
                let (inner, _) = rewrite_group(input, pos, true)?;
                if inner.is_empty() {
                    return None;
                }
                push_operand(
                    &mut parts,
                    &mut pending_op,
                    &mut has_operand,
                    &mut has_top_level_or,
                    format!("({inner})"),
                )?;
            }
            '"' => {
                let rendered = read_quoted(input, pos)?;
                push_operand(
                    &mut parts,
                    &mut pending_op,
                    &mut has_operand,
                    &mut has_top_level_or,
                    rendered,
                )?;
            }
            '[' | ']' => return None,
            _ => {
                read_unquoted(
                    input,
                    pos,
                    &mut parts,
                    &mut pending_op,
                    &mut has_operand,
                    &mut has_top_level_or,
                )?;
            }
        }
    }
    if (in_parens && !closed) || pending_op.is_some() {
        return None;
    }
    Some((parts.join(" "), has_top_level_or))
}

fn read_unquoted(
    input: &str,
    pos: &mut usize,
    parts: &mut Vec<String>,
    pending_op: &mut Option<&'static str>,
    has_operand: &mut bool,
    has_top_level_or: &mut bool,
) -> Option<()> {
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
        return Some(());
    }
    if let Some(op) = boolean_operator(word) {
        if !*has_operand || pending_op.is_some() {
            return None;
        }
        *pending_op = Some(op);
    } else if !is_pubmed_stop_word(word) {
        push_operand(
            parts,
            pending_op,
            has_operand,
            has_top_level_or,
            format!("{word}[Title/Abstract]"),
        )?;
    }
    Some(())
}

/// PubMed joins neighbouring words before it reads an operator, and tagged terms from the left:
/// after OR or NOT, words without an operator between them have no tagged form here.
fn push_operand(
    parts: &mut Vec<String>,
    pending_op: &mut Option<&'static str>,
    has_operand: &mut bool,
    has_top_level_or: &mut bool,
    operand: String,
) -> Option<()> {
    if *has_operand {
        let op = match pending_op.take() {
            Some(op) => op,
            None if matches!(
                parts.iter().rev().nth(1).map(String::as_str),
                Some("OR" | "NOT")
            ) =>
            {
                return None;
            }
            None => "AND",
        };
        if op == "OR" {
            *has_top_level_or = true;
        }
        parts.push(op.to_owned());
    }
    parts.push(operand);
    *has_operand = true;
    Some(())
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

/// PubMed also reads a lower-case `or` and `not` as operators; it ignores a lower-case `and`.
fn boolean_operator(word: &str) -> Option<&'static str> {
    match word {
        "AND" => Some("AND"),
        "OR" | "or" => Some("OR"),
        "NOT" | "not" => Some("NOT"),
        _ => None,
    }
}

const PUBMED_STOP_WORDS: &[&str] = &[
    "a", "an", "the", "of", "in", "on", "at", "to", "for", "by", "with", "from", "as", "into",
    "about", "between", "through", "during", "before", "after", "under", "over", "against",
    "among", "within", "without", "and", "or", "not", "nor", "but", "yet", "so", "is", "are",
    "was", "were", "be", "been", "being", "has", "have", "had", "do", "does", "did", "that",
    "this", "these", "those", "it", "its", "their", "they", "which", "who", "where", "when", "why",
    "how", "than", "then", "if", "while", "all", "any", "both", "each", "more", "most", "other",
    "some", "such", "no", "only", "very", "can", "will", "may", "might",
];

fn is_pubmed_stop_word(word: &str) -> bool {
    // Preserve all-caps biomedical acronyms (e.g., ALL, NO, AT, AS, A).
    if word.chars().all(|c| c.is_ascii_uppercase()) {
        return false;
    }
    PUBMED_STOP_WORDS.contains(&word.to_ascii_lowercase().as_str())
}
