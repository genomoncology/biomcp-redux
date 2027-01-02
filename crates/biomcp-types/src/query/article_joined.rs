//! Typed words beside a gene, a filter or another word option.
//!
//! PubMed, PubTator and Europe PMC bind what stands beside `a OR b` to one of the two alone, each
//! in its own way. Europe PMC also reads a whole query as plain words, its filters included, when
//! one quote or bracket in it doesn't close.
use std::borrow::Cow;

/// Join the typed texts with a space. When more than one is given or `joined` says that a gene or
/// a filter follows, a text with OR or NOT stands in brackets and a sign that doesn't close is left
/// out, as these sources do themselves. Every other text stays as typed.
pub(super) fn join_words(texts: &[&str], joined: bool) -> String {
    let joined = joined || texts.len() > 1;
    texts
        .iter()
        .map(|text| {
            if joined {
                group(text)
            } else {
                Cow::Borrowed(*text)
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn group(text: &str) -> Cow<'_, str> {
    let closed = without_open_signs(text);
    if has_alternatives(&closed) {
        Cow::Owned(format!("({closed})"))
    } else {
        closed
    }
}

/// Whether OR or NOT, in any case, stands outside the quotes of a text.
fn has_alternatives(text: &str) -> bool {
    text.split('"').step_by(2).any(|outside| {
        outside.contains("||")
            || outside
                .split(|c: char| c.is_whitespace() || matches!(c, '(' | ')'))
                .any(|word| word.eq_ignore_ascii_case("or") || word.eq_ignore_ascii_case("not"))
    })
}

/// Leave out each quote, round bracket or final backslash that has no partner. A text of nothing
/// else stays as typed.
fn without_open_signs(text: &str) -> Cow<'_, str> {
    let mut quote = None;
    let mut open = Vec::new();
    let mut lone = Vec::new();
    let mut signs = text.char_indices();
    while let Some((at, sign)) = signs.next() {
        match sign {
            '\\' => {
                if signs.next().is_none() {
                    lone.push(at);
                }
            }
            '"' => quote = if quote.is_some() { None } else { Some(at) },
            _ if quote.is_some() => {}
            '(' => open.push(at),
            ')' if open.pop().is_none() => lone.push(at),
            _ => {}
        }
    }
    if quote.is_none() {
        lone.extend(open);
    } else {
        // Without the open quote, the brackets behind it count, so the text is read once more.
        lone = quote.into_iter().collect();
    }
    if lone.is_empty() {
        return Cow::Borrowed(text);
    }
    let mut kept: String = text
        .char_indices()
        .map(|(at, sign)| if lone.contains(&at) { ' ' } else { sign })
        .collect();
    if quote.is_some() {
        kept = without_open_signs(&kept).into_owned();
    }
    let kept = kept.split_whitespace().collect::<Vec<_>>().join(" ");
    if kept.is_empty() {
        Cow::Borrowed(text)
    } else {
        Cow::Owned(kept)
    }
}

#[cfg(test)]
mod tests {
    use super::join_words;

    #[test]
    fn only_a_joined_text_with_or_or_not_stands_in_brackets() {
        for (texts, joined, sent) in [
            (&["a OR b"][..], false, "a OR b"),
            (&["a OR b"], true, "(a OR b)"),
            (&["a or b"], true, "(a or b)"),
            (&["a || b"], true, "(a || b)"),
            (&["a NOT b"], true, "(a NOT b)"),
            (&["(a OR b)"], true, "((a OR b))"),
            (&["(a) OR (b)"], true, "((a) OR (b))"),
            (&["a b"], true, "a b"),
            (&["\"a or b\" c"], true, "\"a or b\" c"),
            (&["a and/or b"], true, "a and/or b"),
            (&["a OR b", "c"], false, "(a OR b) c"),
            (&["a", "b OR c", "d"], true, "a (b OR c) d"),
        ] {
            assert_eq!(join_words(texts, joined), sent, "{texts:?} {joined}");
        }
    }

    #[test]
    fn a_sign_that_does_not_close_is_left_out_beside_a_filter() {
        for (text, sent) in [
            ("a \"b", "a b"),
            ("a OR \"b", "(a OR b)"),
            ("a (b", "a b"),
            ("a) OR (b", "(a OR b)"),
            ("\"a b\" (c", "\"a b\" c"),
            ("\"a (b\" c", "\"a (b\" c"),
            ("a \"b (c) d", "a b (c) d"),
            ("a \"b (c", "a b c"),
            ("a \\", "a"),
            ("a \\\" b", "a \\\" b"),
            ("\"", "\""),
            ("(", "("),
        ] {
            assert_eq!(join_words(&[text], true), sent, "{text}");
            assert_eq!(join_words(&[text], false), text, "{text}");
        }
    }
}
