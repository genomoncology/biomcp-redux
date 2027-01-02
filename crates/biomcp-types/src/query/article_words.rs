//! What an article search's typed words are: a plain drug name, or text with PubMed's field tags.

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

/// Whether `input` carries a PubMed `[field]` tag such as `KRAS[tiab]`, `"HRS-7058"[Title/Abstract]`,
/// `"KRAS[tiab]"` or `HRS-7058[bogusfield]`.
///
/// Non-tag brackets — such as radiotracer prefixes (`[18F]FDG`, `[177Lu]Lu-PSMA-617`) or
/// chemical ring descriptors (`bicyclo[2.2.1]heptane`) — return `false`.
pub(super) fn has_pubmed_field_tag(input: &str) -> bool {
    let mut pos = 0;
    let mut prev: Option<char> = None;
    while let Some(ch) = input.get(pos..).and_then(|rest| rest.chars().next()) {
        // A tag may follow any sign, as in `CD8+[tiab]`. After a hyphen or an opening bracket stands
        // a part of a name, as in `2-[18F]FDG`.
        if ch == '[' && prev.is_some_and(|c| !matches!(c, '-' | '[' | '(')) {
            let mut probe = pos;
            if let Some(tag) = read_bracket_tag(input, &mut probe) {
                let inner = tag.trim_start_matches('[').trim_end_matches(']').trim();
                let after = input.get(probe..).and_then(|rest| rest.chars().next());
                if is_pubmed_field_tag_name(inner)
                    && after.is_none_or(|c| c.is_whitespace() || matches!(c, ')' | ',' | ';' | '"'))
                {
                    return true;
                }
                pos = probe;
                prev = Some(']');
                continue;
            }
        }
        pos += ch.len_utf8();
        // PubMed reads a tag after a space too, as in `melanoma [mh]`.
        if !ch.is_whitespace() {
            prev = Some(ch);
        }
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
