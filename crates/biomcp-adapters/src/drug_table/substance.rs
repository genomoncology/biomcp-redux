//! A line of the table's first section and what its columns say.
use super::table;

/// A substance in FDA's file, or an NCI entry that has no FDA number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Substance {
    row: usize,
}

pub(super) fn number(cell: &str) -> Option<Substance> {
    cell.parse().ok().map(|row| Substance::at(row))
}

impl Substance {
    pub(super) fn at(row: usize) -> Self {
        Self { row }
    }

    pub(super) fn row(self) -> usize {
        self.row
    }

    fn cell(self, column: usize) -> &'static str {
        // A substance exists only once the table is loaded.
        table().map_or("", |table| table.cell(self, column))
    }

    /// FDA's number (UNII), or NCI's code where FDA has none.
    pub fn id(self) -> &'static str {
        self.cell(0)
    }

    /// FDA's preferred name, or NCI's.
    pub fn name(self) -> &'static str {
        self.cell(1)
    }

    /// The drug this form belongs to and the link that joined them; none for a drug itself.
    pub fn joined(self) -> Option<(Self, &'static str)> {
        number(self.cell(2)).map(|drug| (drug, self.cell(3)))
    }

    /// The drug that a source offered for this one, and the fact that spoke against it.
    pub fn kept_apart(self) -> Option<(Self, &'static str)> {
        number(self.cell(4)).map(|drug| (drug, self.cell(5)))
    }

    /// The `UniProt` numbers of a target, each checked against `UniProt`'s names.
    pub fn uniprot(self) -> impl Iterator<Item = &'static str> {
        self.cell(6).split(',').filter(|number| !number.is_empty())
    }

    /// The targets that FDA's substance file lists for this form, with the kind of action.
    /// FDA doesn't validate them: they are "listed in FDA's substance file", not a finding.
    pub fn targets(self) -> impl Iterator<Item = (Self, &'static str)> {
        let row = |target: &'static str| {
            let (row, action) = target.split_once(' ')?;
            Some((number(row)?, action))
        };
        self.cell(7).split('|').filter_map(row)
    }

    /// The members of a group.
    pub fn members(self) -> impl Iterator<Item = Self> {
        self.cell(8).split(',').filter_map(number)
    }
}
