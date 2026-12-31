//! One drug concept as a row: its names, its target field and its link.
use super::{class::short_name, joined_name, raw::Concept};
use biomcp_types::NcitDrug;

/// Other names a row shows.
const OTHER_NAMES: usize = 5;
/// Preferred names, code names and brands. A synonym is mostly a description, such as "RAS
/// Inhibitor RMC-6236", and an abbreviation has other meanings.
pub(super) const SHOWN: [&str; 4] = ["PT", "CN", "BR", "FB"];

impl Concept {
    /// The drug's names by NCI, its preferred name first.
    fn drug_names(&self) -> Vec<&str> {
        let mut names = vec![self.name.as_ref()];
        names.extend(self.named(&SHOWN));
        spelled(names)
    }

    pub(super) fn named(&self, kinds: &[&str]) -> impl IntoIterator<Item = &str> {
        self.own_names()
            .filter(|name| {
                let kind = name.term_type.as_deref();
                kind.is_some_and(|kind| kinds.contains(&kind))
            })
            .map(|name| name.name.as_ref())
    }

    /// The row, and whether the drug has more names than it shows.
    pub(super) fn drug_row(&self) -> (NcitDrug, bool) {
        let names = self.drug_names();
        let row = NcitDrug {
            name: self.name.clone(),
            other_names: names
                .iter()
                .skip(1)
                .take(OTHER_NAMES)
                .map(|name| (*name).into())
                .collect(),
            target: self
                .targets()
                .map(|link| short_name(&link.related_name))
                .collect(),
            class: Box::default(),
            id: self.code.clone(),
            url: format!(
                "https://evsexplore.nci.nih.gov/evsexplore/concept/ncit/{}",
                self.code
            )
            .into(),
        };
        (row, names.len() > OTHER_NAMES + 1)
    }
}

/// Each name once. Of its spellings the one without a space wins: the trial registry finds
/// "MK-1084" and "MK1084" by either, but neither by "MK 1084".
pub(super) fn spelled<'a>(names: impl IntoIterator<Item = &'a str>) -> Vec<&'a str> {
    let mut kept: Vec<&str> = Vec::new();
    for name in names {
        match kept
            .iter_mut()
            .find(|known| joined_name(known) == joined_name(name))
        {
            Some(known) if known.contains(' ') && !name.contains(' ') => *known = name,
            Some(_) => {}
            None => kept.push(name),
        }
    }
    kept
}
