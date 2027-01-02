//! Whole names in an FDA companion cell: a biomarker, or a test or drug name (1084).
fn inside(c: char) -> bool {
    c.is_alphanumeric() || c == '-'
}

/// For each place the cell names the asked text whole, ignoring case and surrounding spaces,
/// whether the word "Not" directly precedes it. PIK3CA matches "PIK3CA, AKT1, and PTEN" and
/// "PIK3CA  " but not PIK3CA2 (1056); MSI-High in "(Not MSI-High)" is negated (1065).
fn whole(cell: &str, asked: &str) -> Vec<bool> {
    let (cell, asked) = (cell.to_uppercase(), asked.trim().to_uppercase());
    if asked.is_empty() {
        return Vec::new();
    }
    cell.match_indices(asked.as_str())
        .filter(|(at, _)| {
            !cell[..*at].chars().next_back().is_some_and(inside)
                && !cell[at + asked.len()..].chars().next().is_some_and(inside)
        })
        .map(|(at, _)| {
            let before = cell[..at].trim_end();
            before.len() < at
                && before
                    .strip_suffix("NOT")
                    .is_some_and(|rest| !rest.chars().next_back().is_some_and(inside))
        })
        .collect()
}

/// Whether the cell names the asked text whole.
pub(super) fn names(cell: &str, asked: &str) -> bool {
    !whole(cell, asked).is_empty()
}

/// How the cells print a name that a source gives, each spelling once: MAGE-A4 for MAGEA4. Case,
/// hyphens and spaces don't count inside the name, and its two ends are whole words (1755).
pub fn spellings(cells: &[&str], name: &str) -> Vec<Box<str>> {
    let key = crate::hgnc::unmarked(name);
    let mut found: Vec<Box<str>> = Vec::new();
    // A name starts and ends with a letter or digit that has no other beside it.
    let edge = |own: Option<char>, beside: Option<char>| {
        own.is_some_and(|c| c != '-' && !c.is_whitespace()) && !beside.is_some_and(inside)
    };
    for cell in cells {
        if !crate::hgnc::unmarked(cell).contains(&key) {
            continue;
        }
        let places = || cell.char_indices().map(|(at, _)| at).chain([cell.len()]);
        let split = |at: usize| (cell[..at].chars().next_back(), cell[at..].chars().next());
        for start in places().filter(|&at| edge(split(at).1, split(at).0)) {
            for end in places().filter(|&at| at > start && edge(split(at).0, split(at).1)) {
                let printed = &cell[start..end];
                if crate::hgnc::unmarked(printed) == key
                    && !found
                        .iter()
                        .any(|known| known.eq_ignore_ascii_case(printed))
                {
                    found.push(printed.into());
                }
            }
        }
    }
    found
}

/// The asked text as typed, and FDA's other spellings of the same marker.
#[derive(Default)]
pub(super) struct Filter {
    pub(super) terms: Vec<Box<str>>,
}

impl Filter {
    pub(super) fn matches(&self, cell: &str) -> bool {
        self.terms.iter().any(|term| names(cell, term))
    }

    /// Called only on a matching cell. Every occurrence must be negated.
    pub(super) fn negated(&self, cell: &str) -> bool {
        !self.terms.is_empty()
            && self
                .terms
                .iter()
                .flat_map(|term| whole(cell, term))
                .all(|not| not)
    }
}
