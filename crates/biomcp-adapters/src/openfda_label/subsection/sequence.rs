use super::Heading;

fn minor(h: &Heading<'_>) -> Option<u8> {
    // The scanner admits one or two digits per component. A nested heading
    // does not establish the next number at this level.
    match h.number.split_once('.')?.1.as_bytes() {
        [a] => Some(a - b'0'),
        [a, b] => Some((a - b'0') * 10 + (b - b'0')),
        _ => None,
    }
}

/// A figure caption or table cell is weak evidence. Fill each gap in source
/// order, starting at one, without duplicating a sure heading in another part.
pub(super) fn select<'a>(candidates: &[(Heading<'a>, bool)]) -> Vec<Heading<'a>> {
    let sure: std::collections::HashSet<_> = candidates
        .iter()
        .filter(|(_, weak)| !weak)
        .map(|(h, _)| h.number)
        .collect();
    let mut accepted: Vec<Heading<'_>> = Vec::new();
    for part in candidates.chunk_by(|a, b| a.0.part == b.0.part) {
        let mut previous = Some(0);
        for group in part.split_inclusive(|(_, weak)| !weak) {
            let next = group.last().filter(|(_, weak)| !weak).map(|(h, _)| h);
            let mut expected = previous.map(|n| n + 1);
            let start = accepted.len();
            for (h, _) in group.iter().take_while(|(_, weak)| *weak) {
                if minor(h) != expected {
                    continue;
                }
                if group
                    .iter()
                    .filter(|(other, _)| other.number == h.number)
                    .count()
                    != 1
                {
                    break;
                }
                // A field can repeat a study as a standalone part. Its earlier
                // copy can end a weak study, but cannot replace the sure one.
                if sure.contains(h.number) {
                    if accepted.len() > start
                        && candidates.iter().any(|(other, weak)| {
                            !weak
                                && other.part != h.part
                                && other.number == h.number
                                && other.title == h.title
                        })
                        && let Some(last) = accepted.last_mut()
                    {
                        last.section_end = Some((h.part, h.at));
                    }
                    break;
                }
                accepted.push(h.clone());
                expected = expected.map(|n| n + 1);
            }
            if let Some(h) = next {
                previous = minor(h);
                if expected != previous {
                    accepted.truncate(start);
                }
                accepted.push(h.clone());
            }
        }
    }
    accepted
}

/// A number can be known even when two starts compete or the following
/// heading skips a number. A figure caption also introduces a printed title
/// in chapters that omit intermediate headings. Never use this list to slice.
pub(super) fn numbers<'a>(
    candidates: Vec<(Heading<'a>, bool)>,
    parts: &[String],
) -> Vec<Heading<'a>> {
    let mut part = 0;
    let mut expected = 1;
    let mut numbers = Vec::new();
    for (h, weak) in candidates {
        if h.part != part {
            part = h.part;
            expected = 1;
        }
        if let Some(n) = minor(&h) {
            if weak && n != expected {
                let before = parts
                    .get(h.part)
                    .and_then(|p| p.get(..h.at))
                    .unwrap_or_default();
                if n < expected
                    || !before.split_whitespace().rev().take(6).any(|w| {
                        w.eq_ignore_ascii_case("figure")
                            || h.number.starts_with("14.") && w.eq_ignore_ascii_case("image")
                    })
                {
                    continue;
                }
            }
            expected = n + 1;
        }
        numbers.push(h);
    }
    numbers
}

impl Heading<'_> {
    fn position(&self) -> (usize, usize) {
        (self.part, self.at)
    }

    pub(in crate::openfda_label) fn end<'a>(
        &'a self,
        later: impl DoubleEndedIterator<Item = &'a Self> + Clone,
    ) -> Option<(usize, usize)> {
        if let Some(stop) = self.section_end {
            return Some(stop);
        }
        let next = later.clone().find(|h| !self.contains(h))?;
        // A table can repeat the next number. Keep the original reader's
        // last occurrence rule for established boundaries.
        if next.number == self.number {
            return Some(next.position());
        }
        Some(
            later
                .rev()
                .find(|h| h.number == next.number)
                .unwrap_or(next)
                .position(),
        )
    }
}

fn caption(before: &str) -> bool {
    let Some(word) = before.split_whitespace().next_back() else {
        return false;
    };
    // A field may print its own title twice before the first study.
    let mut words = before.split_whitespace();
    if words
        .next()
        .is_some_and(|n| n.trim_end_matches('.') == "14")
        && words.enumerate().all(|(i, w)| {
            if i % 2 == 0 {
                w.eq_ignore_ascii_case("clinical")
            } else {
                w.eq_ignore_ascii_case("studies") || w.eq_ignore_ascii_case("trials")
            }
        })
    {
        return false;
    }
    let lower = word.to_ascii_lowercase();
    matches!(
        lower.as_str(),
        "figure" | "figures" | "table" | "tables" | "study" | "studies" | "trial" | "trials"
    ) || matches!(
        lower.trim_end_matches('.'),
        "fig" | "figs" | "tab" | "tabs" | "tbl" | "tbls" | "stdy" | "trl" | "trls"
    )
}

fn study_heading(h: &Heading<'_>, parts: &[String]) -> bool {
    if !h.number.starts_with("14.") {
        return false;
    }
    let Some(text) = parts.get(h.part) else {
        return false;
    };
    let (before, rest) = text.split_at(h.at);
    // The last decimal of a table may sit just before a figure caption.
    !(caption(before)
        || before.trim_end().ends_with(')') && rest.split_whitespace().nth(1) == Some("Figure"))
}

pub(super) fn studies<'a>(
    candidates: &[(Heading<'a>, bool)],
    parts: &[String],
    listing: bool,
) -> Vec<Heading<'a>> {
    let eligible: Vec<_> = candidates
        .iter()
        .filter(|(h, _)| study_heading(h, parts))
        .cloned()
        .collect();
    if listing {
        return numbers(eligible, parts);
    }
    let mut selected = select(&eligible);
    let established: Vec<_> = candidates
        .iter()
        .filter(|(_, weak)| !weak)
        .map(|(h, _)| h)
        .collect();
    let mut rest = selected.as_mut_slice();
    while let Some((h, later)) = rest.split_first_mut() {
        rest = later;
        let end = h.end(rest.iter());
        match established.binary_search_by_key(&h.position(), |p| p.position()) {
            Ok(i) => {
                // An old stop can be a measurement. Hiding its number must
                // never extend the preceding established part.
                let original = h.end(established.iter().skip(i + 1).copied());
                h.section_end = original.into_iter().chain(end).min();
            }
            Err(_) => {
                h.unclear = candidates.iter().any(|(other, _)| {
                    other.position() > h.position()
                        && end.is_none_or(|stop| other.position() < stop)
                        && other.number.starts_with("14.")
                        && minor(other) > minor(h)
                });
            }
        }
    }
    selected
}
