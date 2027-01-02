//! Whole names in an FDA companion cell: a biomarker, or a test or drug name (1084).
fn inside(c: char) -> bool {
    c.is_alphanumeric() || c == '-'
}

/// A hyphen or a space, which a name from HGNC or the NCI Thesaurus may have where FDA's cell has
/// the other or neither: NCI's "MSI high" is FDA's "MSI-High" (1755).
fn mark(c: char) -> bool {
    c == '-' || c == ' '
}

/// The word that negates the marker after it. It is never a marker's name itself.
const NOT: &str = "NOT";

/// The end of `name` in `rest` when `rest` begins with it, letter case aside, and with `loose`
/// hyphens and spaces aside too.
fn end(rest: &str, name: &str, loose: bool) -> Option<usize> {
    let skipped = |c: &char| loose && mark(*c);
    let mut name = name
        .chars()
        .filter(|c| !skipped(c))
        .flat_map(char::to_uppercase)
        .peekable();
    let mut end = 0;
    for (at, c) in rest.char_indices() {
        if name.peek().is_none() {
            break;
        }
        if skipped(&c) {
            continue;
        }
        if !c.to_uppercase().all(|upper| name.next() == Some(upper)) {
            return None;
        }
        end = at + c.len_utf8();
    }
    (name.peek().is_none() && end > 0).then_some(end)
}

/// Each place the cell names the text whole, as the cell prints it, and whether the word "Not"
/// directly precedes it. PIK3CA matches "PIK3CA, AKT1, and PTEN" and "PIK3CA  " but not PIK3CA2
/// (1056); MSI-High in "(Not MSI-High)" is negated (1065).
fn whole<'c>(cell: &'c str, asked: &str, loose: bool) -> Vec<(&'c str, bool)> {
    let asked = asked.trim();
    let starts = cell.char_indices().filter(|(at, c)| {
        !(loose && mark(*c)) && !cell[..*at].chars().next_back().is_some_and(inside)
    });
    starts
        .filter_map(|(at, _)| {
            let rest = &cell[at..];
            let end = end(rest, asked, loose)?;
            if rest[end..].chars().next().is_some_and(inside) {
                return None;
            }
            let before = cell[..at].trim_end();
            let upper = before.to_uppercase();
            let not = before.len() < at
                && upper
                    .strip_suffix(NOT)
                    .is_some_and(|rest| !rest.chars().next_back().is_some_and(inside));
            Some((&rest[..end], not))
        })
        .collect()
}

/// Whether the cell names the asked text whole.
pub(super) fn names(cell: &str, asked: &str) -> bool {
    !whole(cell, asked, false).is_empty()
}

/// The biomarker cells of one copy of FDA's table, for whoever looks a typed marker up in HGNC
/// and the NCI Thesaurus before the rows are searched.
#[derive(Debug)]
pub struct Printed<'r> {
    pub(super) cells: Vec<&'r str>,
}

impl Printed<'_> {
    /// How the cells print a name that a source gives, hyphens, spaces and letter case aside:
    /// "MAGE-A4" for HGNC's MAGEA4. Each spelling once, in table order.
    pub fn spellings(&self, name: &str) -> Vec<Box<str>> {
        let mut found: Vec<Box<str>> = Vec::new();
        for cell in &self.cells {
            for (printed, _) in whole(cell, name, true) {
                if printed.eq_ignore_ascii_case(NOT) {
                    continue;
                }
                if !found.iter().any(|known| known.as_ref() == printed) {
                    found.push(printed.into());
                }
            }
        }
        found
    }

    /// Every biomarker cell FDA's table prints, once whatever its letter case, in table order.
    pub fn cells(&self) -> Vec<Box<str>> {
        let mut found: Vec<Box<str>> = Vec::new();
        for cell in &self.cells {
            let line = cell.split_whitespace().collect::<Vec<_>>().join(" ");
            if !line.is_empty() && !found.iter().any(|known| known.eq_ignore_ascii_case(&line)) {
                found.push(line.into());
            }
        }
        found
    }
}

/// The asked text as typed, and the other spellings of the same marker that the cells print.
#[derive(Default)]
pub(super) struct Filter<'a> {
    asked: Option<&'a str>,
    pub(super) printed: Vec<Box<str>>,
}

impl<'a> Filter<'a> {
    pub(super) fn new(asked: &'a str, printed: Vec<Box<str>>) -> Self {
        Self {
            asked: Some(asked),
            printed,
        }
    }

    /// Every place the cell names the marker, and whether it is negated there.
    fn places(&self, cell: &str) -> Vec<bool> {
        let typed = self.asked.iter().flat_map(|asked| whole(cell, asked, false));
        let printed = self.printed.iter().flat_map(|name| whole(cell, name, true));
        typed.chain(printed).map(|(_, not)| not).collect()
    }

    pub(super) fn matches(&self, cell: &str) -> bool {
        !self.places(cell).is_empty()
    }

    /// Called only on a matching cell. Every occurrence must be negated.
    pub(super) fn negated(&self, cell: &str) -> bool {
        let places = self.places(cell);
        !places.is_empty() && places.into_iter().all(|not| not)
    }
}
