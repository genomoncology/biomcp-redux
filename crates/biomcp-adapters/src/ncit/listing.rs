//! The drugs of the target's concepts: those whose target field names it, then those that only
//! stand in a class against it. Whatever NCI was asked for and didn't return is counted.
use super::{
    CONCEPTS,
    class::{Names, short_name},
    raw::{self, Concept},
};
use biodata::NcitId;
use biomcp_fetch::{Arg, Input, Leg, Read, RequestError};
use biomcp_types::{NcitDrug, NcitTarget};
use std::collections::{BTreeMap, BTreeSet};

/// What a target's records are read with.
pub(super) const WITH_LINKS: &str = "synonyms,properties,children,inverseAssociations,inverseRoles";
/// What a drug's record is read with. Its parents are the classes it stands in.
const DRUG: &str = "synonyms,properties,associations,parents";
/// Records per list request; the codes go into the address.
const RECORDS: usize = 400;

/// Drugs as rows, and what the list leaves out.
#[derive(Debug, Default)]
pub struct Listed {
    /// Every drug once.
    pub rows: Vec<NcitDrug>,
    /// The target concepts read, with their number of drugs.
    pub targets: Vec<NcitTarget>,
    /// Whether the list is of the words as typed and not of the gene they name.
    pub as_typed: bool,
    /// The Thesaurus version that the records name.
    pub version: Option<Box<str>>,
    /// Drugs left out because NCI has retired their concept.
    pub retired: u64,
    /// Drugs with more other names than a row shows.
    pub shortened: u64,
    /// Search rows and records that NCI has and didn't return.
    pub unread_rows: u64,
    /// Classes of drugs that hang on the target or in one of its classes, by name; not opened.
    pub unopened: Vec<Box<str>>,
    /// The failure of a request after the first.
    pub unread: Option<RequestError>,
}

impl Listed {
    /// An empty list from a search page, which may have fewer rows than match.
    pub(super) fn of(page: &raw::Search) -> Self {
        Self {
            unread_rows: page.missing(),
            ..Self::default()
        }
    }
    pub(super) fn note_version(&mut self, concept: &Concept) {
        if self.version.is_none() {
            self.version.clone_from(&concept.version);
        }
    }
    pub(super) fn add(&mut self, concept: &Concept, class: Box<[Box<str>]>) {
        let (mut row, more) = concept.drug_row();
        row.class = class;
        self.shortened += u64::from(more);
        self.rows.push(row);
    }
    pub(super) fn sort(&mut self) {
        self.rows.sort_by_cached_key(|row| row.name.to_lowercase());
    }

    /// Read the drugs of the target concepts `codes`, then the other drugs of its classes. `page`
    /// holds the records that a search has read already.
    pub(super) fn fill(
        &mut self,
        leg: &Leg<'_>,
        page: &[Concept],
        codes: &BTreeSet<&NcitId>,
        mut names: Names,
    ) {
        let mut direct = BTreeSet::new();
        let read = self.beyond(leg, page, codes, WITH_LINKS);
        let targets = held(page, codes).chain(&read);
        for concept in targets.filter(|concept| !concept.retired()) {
            self.note_version(concept);
            names.add_own(concept);
            let drugs: BTreeSet<_> = concept.targeted_by().map(|l| &l.related_code).collect();
            if !drugs.is_empty() {
                self.targets.push(NcitTarget {
                    id: concept.code.clone(),
                    name: short_name(&concept.name),
                    drugs: drugs.len() as u64,
                });
                direct.extend(drugs.into_iter().cloned());
            }
        }
        let records = self.records(leg, &direct.iter().collect(), DRUG);
        // Those that a drug stands in, and those that the search has read already.
        let classes: BTreeSet<_> = records
            .iter()
            .flat_map(Concept::parents)
            .map(|class| (&class.code, class.name.as_ref()))
            .chain(page.iter().map(|class| (&class.code, class.name.as_ref())))
            .filter(|(_, name)| names.has_class(name))
            .map(|(code, _)| code)
            .collect();
        // A class that is opened below is no drug, even where NCI ties it to the target like one.
        for record in records.iter().filter(|r| !classes.contains(&r.code)) {
            self.take(record, Box::default());
        }
        self.sort();
        self.fill_classes(leg, page, &classes, &direct);
    }

    /// A class says less than the target field, so its drugs come last, and only those that the
    /// target field doesn't tie.
    fn fill_classes(
        &mut self,
        leg: &Leg<'_>,
        page: &[Concept],
        classes: &BTreeSet<&NcitId>,
        direct: &BTreeSet<NcitId>,
    ) {
        let first = std::mem::take(&mut self.rows);
        let read = self.beyond(leg, page, classes, "children");
        let mut members: BTreeMap<&NcitId, Vec<Box<str>>> = BTreeMap::new();
        for class in held(page, classes).chain(&read) {
            for member in class.children() {
                if !direct.contains(&member.code) && !classes.contains(&member.code) {
                    let classes = members.entry(&member.code).or_default();
                    classes.push(class.name.clone());
                }
            }
        }
        for record in self.records(leg, &members.keys().copied().collect(), DRUG) {
            if let Some(class) = members.remove(&record.code) {
                self.take(&record, class.into());
            }
        }
        self.sort();
        self.rows.splice(..0, first);
    }

    /// Add a drug's row, or say why it has none.
    fn take(&mut self, concept: &Concept, class: Box<[Box<str>]>) {
        self.note_version(concept);
        if concept.is_class() {
            self.unopened.push(short_name(&concept.name));
        } else if concept.retired() {
            self.retired += 1;
        } else {
            self.add(concept, class);
        }
    }

    /// The records of `codes` that `page` doesn't hold.
    fn beyond(
        &mut self,
        leg: &Leg<'_>,
        page: &[Concept],
        codes: &BTreeSet<&NcitId>,
        include: &str,
    ) -> Vec<Concept> {
        let known: BTreeSet<_> = page.iter().map(|concept| &concept.code).collect();
        self.records(leg, &codes.difference(&known).copied().collect(), include)
    }

    /// Read the records of `codes`. What NCI leaves out, or what a request that failed after the
    /// first answer would have given, is counted.
    fn records(&mut self, leg: &Leg<'_>, codes: &BTreeSet<&NcitId>, include: &str) -> Vec<Concept> {
        let mut records = Vec::new();
        let codes: Vec<_> = codes.iter().copied().collect();
        for asked in codes.chunks(RECORDS) {
            if self.unread.is_none() {
                let list: Vec<_> = asked.iter().map(ToString::to_string).collect();
                match leg.call(
                    &CONCEPTS,
                    Input::Params(&[
                        ("include", Arg::Text(include)),
                        ("list", Arg::Text(&list.join(","))),
                    ]),
                    Read::<raw::Records>::json(),
                ) {
                    Ok(reply) => records.extend(reply.value.0),
                    Err(error) => self.unread = Some(error),
                }
            }
        }
        records.retain(|record: &Concept| codes.contains(&&record.code));
        let read: BTreeSet<_> = records.iter().map(|record| &record.code).collect();
        let missing = codes.iter().filter(|code| !read.contains(*code)).count();
        self.unread_rows += missing as u64;
        records
    }
}

/// The concepts of a page that have one of these codes.
fn held<'c>(page: &'c [Concept], codes: &BTreeSet<&NcitId>) -> impl Iterator<Item = &'c Concept> {
    page.iter().filter(|concept| codes.contains(&concept.code))
}
