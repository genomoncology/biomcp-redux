//! Locate dotted prescribing-information headings in native label text.

mod sequence;

#[derive(Debug, Clone)]
pub(super) struct Heading<'a> {
    pub part: usize,
    pub at: usize,
    pub section_end: Option<(usize, usize)>,
    pub unclear: bool,
    pub number: &'a str,
    pub title: &'a str,
}

impl Heading<'_> {
    pub(super) fn matches(&self, asked: &str) -> bool {
        self.number == asked
            || biomcp_types::same_spelling(self.title, asked)
            || biomcp_types::same_spelling(&self.printed(), asked)
    }

    pub(super) fn printed(&self) -> String {
        format!("{} {}", self.number, self.title)
    }

    pub(super) fn contains(&self, next: &Self) -> bool {
        next.number
            .strip_prefix(self.number)
            .is_some_and(|rest| rest.starts_with('.'))
    }
}

pub(super) fn spl_headings<'a>(
    parts: &'a [String],
    titles: &[Vec<super::raw::SplTitle>],
) -> Vec<Heading<'a>> {
    let mut found = Vec::new();
    for (part, (text, spans)) in parts.iter().zip(titles).enumerate() {
        for span in spans {
            let Some((number, title)) = text
                .get(span.start..span.title_end)
                .and_then(|s| s.trim().split_once(char::is_whitespace))
            else {
                continue;
            };
            if number.contains('.')
                && number
                    .split('.')
                    .all(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
            {
                found.push(Heading {
                    part,
                    at: span.start,
                    section_end: Some((part, span.section_end)),
                    unclear: false,
                    number,
                    title: title.trim(),
                });
            }
        }
    }
    found
}

/// Keep the original heading boundaries in every chapter. Only clinical studies
/// use additional candidates for text selection. Other chapters can list them.
pub(super) fn headings<'a>(parts: &'a [String], field: &str, listing: bool) -> Vec<Heading<'a>> {
    let mut found = Vec::new();
    for (part, text) in parts.iter().enumerate() {
        let mut previous = ' ';
        for (at, ch) in text.char_indices() {
            if ch.is_ascii_digit()
                && previous.is_whitespace()
                && let Some(candidate) = heading_at(part, text, at, field, listing)
            {
                found.push(candidate);
            }
            previous = ch;
        }
    }
    if field == "clinical_studies" {
        sequence::studies(&found, parts, listing)
    } else if listing {
        sequence::numbers(found, parts)
    } else {
        sequence::select(&found)
    }
}

fn heading_at<'a>(
    part: usize,
    text: &'a str,
    at: usize,
    field: &str,
    listing: bool,
) -> Option<(Heading<'a>, bool)> {
    let (before, rest) = text.split_at(at);
    let boundary = before.trim_end_matches(|c: char| c.is_whitespace() && c != '\n' && c != '\r');
    let end = rest.find(char::is_whitespace)?;
    let (number, rest) = rest.split_at(end);
    if !number.contains('.')
        || !number
            .split('.')
            .all(|sub| !sub.is_empty() && sub.len() <= 2 && sub.bytes().all(|c| c.is_ascii_digit()))
    {
        return None;
    }
    let major = number.split('.').next()?;
    let studies = field == "clinical_studies";
    let parent = text.split_whitespace().next()?.trim_end_matches('.');
    let chapter = parent == major && biomcp_types::openfda_label_field(major) == Some(field);
    let text = rest.trim_start();
    let known_boundary = boundary.is_empty()
        || boundary.ends_with(['\n', '\r', '.', ')', ']'])
        || after_parent(boundary, major)
        || after_flattened_table(boundary, major);
    let known = known_boundary
        .then(|| standalone_title(text).or_else(|| title(text, false)))
        .flatten();
    let title = if let Some(title) = known {
        title
    } else {
        if !(studies || listing)
            || !chapter
            || reference(boundary)
            || number.matches('.').count() != 1
            || !possible_title(text)
            || studies && numeric_row(boundary, text)
        {
            return None;
        }
        title(text, true)?
    };
    Some((
        Heading {
            part,
            at,
            section_end: None,
            unclear: false,
            number,
            title,
        },
        known.is_none(),
    ))
}

/// Either end of a range or the third value in a run of decimal cells
/// can happen to be the next expected number.
fn numeric_row(before: &str, text: &str) -> bool {
    let decimal = |s: &str| s.contains('.') && s.parse::<f64>().is_ok();
    // A real heading can also follow two cells. Reject only a continuing run.
    if !text.split_whitespace().take(9).any(decimal) {
        return false;
    }
    let mut words = before.split_whitespace().rev();
    matches!((words.next(), words.next()), (Some(last), Some(prev))
        if decimal(prev) && (decimal(last) || matches!(last, "-" | "–" | "—")))
}

/// Allow a word or dose after the opening word of a flattened heading.
/// A table statistic such as "14.6 RR = 0.87" has a capitalized token too.
fn possible_title(text: &str) -> bool {
    text.split_whitespace().nth(1).is_some_and(|word| {
        word.contains(char::is_alphabetic) || word.starts_with(|c: char| c.is_ascii_digit())
    })
}

fn reference(before: &str) -> bool {
    before.ends_with(['(', '['])
        || before.ends_with("Refer to")
        || before.ends_with("refer to")
        || before.ends_with("see Clinical Studies")
        || before.split_whitespace().next_back().is_some_and(|word| {
            ["see", "section", "sections"]
                .iter()
                .any(|r| word.eq_ignore_ascii_case(r))
        })
}

/// A mention can be a cross-reference or a measurement. Neither locates a heading.
/// Match complete numbers so 14.20 does not supply 14.2.
pub(super) fn mentions(parts: &[String], asked: &str) -> bool {
    asked.contains('.')
        && asked
            .split('.')
            .all(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
        && parts.iter().any(|part| {
            part.match_indices(asked).any(|(at, _)| {
                let (left, rest) = part.split_at(at);
                let (_, right) = rest.split_at(asked.len());
                !left.ends_with(|c: char| c.is_ascii_digit())
                    && !right.starts_with(|c: char| c.is_ascii_digit())
            })
        })
}

/// A field may start with its own number and uppercase title on the same line.
fn after_parent(before: &str, major: &str) -> bool {
    before
        .trim_start()
        .split_once(char::is_whitespace)
        .is_some_and(|(number, title)| {
            number == major && title.chars().all(|ch| !ch.is_lowercase())
        })
}

/// A numbered field can flatten the last table row and the next heading onto one line.
fn after_flattened_table(before: &str, major: &str) -> bool {
    let mut words = before.split_whitespace();
    if words.next() != Some(major) {
        return false;
    }
    let abbreviation = |word: &str| word.len() <= 3 && word.bytes().all(|b| b.is_ascii_uppercase());
    words
        .next_back()
        .zip(words.next_back())
        .is_some_and(|(last, previous)| {
            abbreviation(previous)
                && (abbreviation(last) || last.bytes().all(|b| b.is_ascii_digit() || b == b'.'))
        })
}

fn standalone_title(text: &str) -> Option<&str> {
    let (line, _) = text.split_once('\n')?;
    let title = line.trim_end();
    (title.starts_with(char::is_uppercase) && !title.ends_with(['.', ':', ';', '!', '?']))
        .then_some(title)
}

/// Titles on flattened lines use title case. A capitalized word before lowercase
/// prose begins the sentence, rather than extending the title.
fn title(text: &str, weak: bool) -> Option<&str> {
    let line = text.lines().next()?;
    let mut rest = line;
    let mut end = 0;
    while let Some(word) = rest.split_whitespace().next() {
        let (_, after) = rest.trim_start().split_at(word.len());
        rest = after;
        // A study title can begin with a mixed-case abbreviation such as dMMR.
        let abbreviation = weak
            && end == 0
            && word.starts_with(char::is_lowercase)
            && word
                .chars()
                .skip(1)
                .filter(char::is_ascii_uppercase)
                .count()
                >= 2;
        if !(word.starts_with(char::is_uppercase) || abbreviation || weak && word == "von") {
            if end > 0 && connector(word) {
                continue;
            }
            break;
        }
        let next = rest.split_whitespace().find(|word| !connector(word));
        if end > 0 && next.is_some_and(|word| word.starts_with(char::is_lowercase)) {
            break;
        }
        // A genus initial or a title prefix can precede the rest of the heading.
        if weak && end == 0 {
            if word.ends_with(':') {
                return Some(word);
            }
            if word.len() == 2 && word.ends_with('.') {
                let species = rest.split_whitespace().next()?;
                if species.starts_with(char::is_lowercase) {
                    return line.get(..line.len() - rest.trim_start().len() + species.len());
                }
            }
        }
        if word.ends_with(['.', ':', ';', '!', '?']) {
            break;
        }
        end = line.len() - rest.len();
    }
    line.get(..end).filter(|title| !title.is_empty())
}

fn connector(word: &str) -> bool {
    matches!(
        word,
        "a" | "an"
            | "and"
            | "at"
            | "by"
            | "for"
            | "in"
            | "of"
            | "on"
            | "or"
            | "the"
            | "to"
            | "with"
            | "without"
    )
}
