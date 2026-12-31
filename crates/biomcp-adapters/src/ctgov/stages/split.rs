//! Split combination intervention names and alias strings into individual drug names,
//! preserving doses (`10 mg/kg`, `100 mg/m2`), numeric commas (`3, 4-dihydro`), and CD4+/HER2+.
const DOSE_SLASH_UNITS: &str = "mg mcg ug µg ng g kg ml l dl ul µl m2 m² iu u hr h min sec day d wk week dose cycle meq mmol \
    mol kcal cc cm mm % wt vol v w";

const PLUS_MARKERS: &[&str] = &["cd4", "cd8", "cd19", "cd20", "her2", "hla", "pd-l1"];

/// Split a combination intervention or alias into its individual drug strings.
pub(super) fn split_combo(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for phrase in split_joiner_phrases(text) {
        for plus_piece in split_plus(&phrase) {
            for slash_piece in split_slash(plus_piece) {
                for comma_piece in split_comma(slash_piece) {
                    let trimmed =
                        trim_leading_conj(comma_piece.trim().trim_end_matches('.').trim());
                    if !trimmed.is_empty() {
                        out.push(trimmed.to_owned());
                    }
                }
            }
        }
    }
    out
}

/// The parts of a combination written out with a slash or "and", without form and salt words;
/// nothing for a name of one drug.
pub(super) fn written_parts(name: &str) -> Vec<Box<str>> {
    let parts: Vec<Box<str>> = split_slash(name)
        .into_iter()
        .flat_map(|piece| piece.split(" and "))
        .map(|part| super::names::strip_affixes(part).into())
        .collect();
    let named = |part: &str| part.chars().filter(|c| c.is_alphabetic()).count() >= 3;
    if parts.len() > 1 && parts.iter().all(|part| named(part)) {
        parts
    } else {
        Vec::new()
    }
}

fn trim_leading_conj(text: &str) -> &str {
    let lower = text.to_ascii_lowercase();
    if lower.starts_with("and ") {
        text.get(4..).map_or(text, str::trim)
    } else if lower.starts_with("& ") {
        text.get(2..).map_or(text, str::trim)
    } else {
        text
    }
}

fn split_joiner_phrases(text: &str) -> Vec<String> {
    const JOINERS: &[&str] = &[
        " in combination with ",
        " followed by ",
        " plus ",
        " with ",
        " and ",
        " & ",
    ];
    let mut parts = vec![text.to_owned()];
    for joiner in JOINERS {
        let mut next = Vec::new();
        for part in parts {
            let lower = part.to_ascii_lowercase();
            let mut start = 0;
            while let Some(rel) = lower.get(start..).and_then(|s| s.find(joiner)) {
                let at = start + rel;
                if let Some(piece) = part.get(start..at) {
                    next.push(piece.to_owned());
                }
                start = at + joiner.len();
            }
            if let Some(tail) = part.get(start..) {
                next.push(tail.to_owned());
            }
        }
        parts = next;
    }
    parts
}

fn split_plus(text: &str) -> Vec<&str> {
    let (mut parts, mut start) = (Vec::new(), 0);
    for (at, _) in text.match_indices('+') {
        let Some(before) = text.get(start..at) else {
            continue;
        };
        let token = before
            .split(|c: char| c.is_whitespace() || matches!(c, '(' | '[' | '/'))
            .next_back()
            .unwrap_or_default()
            .to_ascii_lowercase();
        if PLUS_MARKERS.contains(&token.as_str()) {
            continue;
        }
        parts.push(before);
        start = at + 1;
    }
    if let Some(tail) = text.get(start..) {
        parts.push(tail);
    }
    parts
}

fn split_slash(text: &str) -> Vec<&str> {
    let (mut parts, mut start) = (Vec::new(), 0);
    for (at, _) in text.match_indices('/') {
        let (Some(before), Some(after)) = (text.get(start..at), text.get(at + 1..)) else {
            continue;
        };
        let prev = before
            .trim_end()
            .split(|c: char| c.is_whitespace() || matches!(c, '(' | '[' | ',' | ';'))
            .next_back()
            .unwrap_or_default()
            .trim_matches(|c: char| matches!(c, '.' | ')' | ']'));
        let next = after
            .trim_start()
            .split(|c: char| c.is_whitespace() || matches!(c, ')' | ']' | ',' | ';' | '/'))
            .next()
            .unwrap_or_default()
            .trim_matches(|c: char| matches!(c, '.' | '(' | '['));
        let dose_slash = super::names::is_word(prev, DOSE_SLASH_UNITS)
            || super::names::is_word(next, DOSE_SLASH_UNITS)
            || super::names::is_attached_dose(prev)
            || (super::names::is_dose_number(prev) && super::names::is_dose_number(next))
            || (prev.eq_ignore_ascii_case("w") && next.eq_ignore_ascii_case("o"));
        if dose_slash {
            continue;
        }
        parts.push(before);
        start = at + 1;
    }
    if let Some(tail) = text.get(start..) {
        parts.push(tail);
    }
    parts
}

fn split_comma(text: &str) -> Vec<&str> {
    let (mut parts, mut start) = (Vec::new(), 0);
    for (at, _) in text.match_indices(',') {
        let (Some(before), Some(after)) = (text.get(start..at), text.get(at + 1..)) else {
            continue;
        };
        let prev_digit = before
            .trim_end()
            .chars()
            .last()
            .is_some_and(|c| c.is_ascii_digit());
        let next_digit = after
            .trim_start()
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_digit());
        if prev_digit && next_digit {
            continue;
        }
        parts.push(before);
        start = at + 1;
    }
    if let Some(tail) = text.get(start..) {
        parts.push(tail);
    }
    parts
}

pub(super) fn word_tokens(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    for ch in text.chars() {
        if ch.is_alphanumeric() {
            for low in ch.to_lowercase() {
                cur.push(low);
            }
        } else if !cur.is_empty() {
            out.push(std::mem::take(&mut cur));
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// Precompiled whole-word term for fast, allocation-free scanning across streamed studies.
pub(super) struct WordTerm {
    key: Box<str>,
    max_span: usize,
}

impl WordTerm {
    pub(super) fn compile(term: &str) -> Option<Self> {
        let key = crate::ncit::joined_name(term);
        if key.len() < 3 {
            return None;
        }
        let max_span = word_tokens(term).len().saturating_add(1).max(2);
        Some(Self {
            key: key.into_boxed_str(),
            max_span,
        })
    }

    pub(super) fn matches_tokens(
        &self,
        tokens: &[String],
        asked_product_forms: &std::collections::BTreeSet<String>,
    ) -> bool {
        let target = self.key.as_ref();
        for start in 0..tokens.len() {
            let Some(first) = tokens.get(start) else {
                break;
            };
            if !target.starts_with(first.as_str()) {
                continue;
            }
            if first.len() == target.len() {
                if !adjacent_unasked(tokens, start, start, asked_product_forms) {
                    return true;
                }
                continue;
            }
            let mut acc = String::with_capacity(target.len());
            acc.push_str(first);
            for end in (start + 1)..(start + self.max_span).min(tokens.len()) {
                if let Some(tok) = tokens.get(end) {
                    acc.push_str(tok);
                }
                if acc.len() >= target.len() {
                    if acc == target && !adjacent_unasked(tokens, start, end, asked_product_forms) {
                        return true;
                    }
                    break;
                }
                if !target.starts_with(acc.as_str()) {
                    break;
                }
            }
        }
        false
    }
}

fn adjacent_unasked(
    tokens: &[String],
    start: usize,
    end: usize,
    asked_product_forms: &std::collections::BTreeSet<String>,
) -> bool {
    let prev = start.checked_sub(1).and_then(|i| tokens.get(i));
    let next = tokens.get(end + 1);
    [prev, next].into_iter().flatten().any(|adj| {
        super::names::is_product_form(adj) && !asked_product_forms.contains(adj.as_str())
    })
}
