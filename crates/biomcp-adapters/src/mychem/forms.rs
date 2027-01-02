//! What ChEMBL states about the molecules that carry a word in a name, from MyChem's copy: each
//! molecule's names, parent, active molecule and structure. They decide whether two names are one
//! drug (1759).
use crate::raw::OneOrMany;
use biomcp_fetch::{Arg, BadReply, Input, Leg, Read, Reply, RequestError};
use biomcp_types::DrugNameMatch;
use serde::Deserialize;

const FIELDS: &str = "chembl.molecule_chembl_id,chembl.pref_name,chembl.molecule_type,chembl.inchi,\
                      chembl.molecule_hierarchy,chembl.molecule_synonyms";
/// Rows read at once. "Potassium" has 107; a word with more, such as "sodium" with 812, is
/// followed by a read of the whole name.
const ROWS: u32 = 250;

/// The molecules whose names carry one of the asked phrases.
#[derive(Debug, Default)]
pub struct Molecules {
    /// The molecules read.
    pub rows: Vec<Molecule>,
    /// Whether every molecule that carries a phrase was read.
    pub whole: bool,
}

/// One molecule as ChEMBL states it.
#[derive(Clone, Debug, Deserialize)]
pub struct Molecule {
    #[serde(rename = "molecule_chembl_id")]
    id: Option<Box<str>>,
    pref_name: Option<Box<str>>,
    molecule_type: Option<Box<str>>,
    inchi: Option<Box<str>>,
    molecule_hierarchy: Option<Hierarchy>,
    molecule_synonyms: Option<OneOrMany<Synonym>>,
    /// The parent, where the structure adds only water to it: a hydrate is the molecule itself.
    #[serde(skip)]
    dry: Option<Box<str>>,
}
#[derive(Clone, Debug, Deserialize)]
struct Hierarchy {
    parent_chembl_id: Option<Box<str>>,
    active_chembl_id: Option<Box<str>>,
}
#[derive(Clone, Debug, Deserialize)]
struct Synonym {
    molecule_synonym: Option<Box<str>>,
    syn_type: Option<Box<str>>,
}
#[derive(Deserialize)]
struct Page {
    total: u64,
    hits: Vec<Hit>,
}
#[derive(Deserialize)]
struct Hit {
    chembl: Option<OneOrMany<Molecule>>,
}
impl Reply for Page {
    fn check(&self) -> Result<(), BadReply> {
        if self.hits.is_empty() && self.total > 0 {
            return Err(BadReply);
        }
        Ok(())
    }
}

/// Read the molecules whose parent is one of `parents`, each parent with them.
pub fn family(leg: &Leg<'_>, parents: &[String]) -> Result<Molecules, RequestError> {
    let parents = parents.iter();
    let q = parents.map(|id| format!("chembl.molecule_hierarchy.parent_chembl_id:\"{id}\""));
    read(leg, &q.collect::<Vec<_>>().join(" OR "))
}

/// Read the molecules whose preferred name or synonym holds one of `phrases`.
pub fn molecules(leg: &Leg<'_>, phrases: &[String]) -> Result<Molecules, RequestError> {
    let q = phrases
        .iter()
        .map(|phrase| phrase.replace(['\\', '"'], " "))
        .flat_map(|phrase| {
            [
                format!("chembl.pref_name:\"{phrase}\""),
                format!("chembl.molecule_synonyms.molecule_synonym:\"{phrase}\""),
            ]
        })
        .collect::<Vec<_>>()
        .join(" OR ");
    read(leg, &q)
}

fn read(leg: &Leg<'_>, q: &str) -> Result<Molecules, RequestError> {
    let reply = leg
        .call(
            &super::SEARCH,
            Input::Params(&[
                ("q", Arg::Text(q)),
                ("size", Arg::Num(ROWS.into())),
                ("fields", Arg::Text(FIELDS)),
            ]),
            Read::<Page>::json(),
        )?
        .value;
    let whole = reply.hits.len() as u64 == reply.total;
    let rows = reply.hits.into_iter().filter_map(|hit| hit.chembl);
    let mut rows: Vec<Molecule> = rows.flat_map(OneOrMany::values).collect();
    let dry: Vec<_> = rows.iter().map(|own| own.without_water(&rows)).collect();
    for (own, dry) in rows.iter_mut().zip(dry) {
        own.dry = dry;
    }
    Ok(Molecules { rows, whole })
}

impl Molecules {
    /// The molecules that a name means: those it is the preferred name of, else a synonym of.
    /// A trade name means a product.
    pub fn named(&self, name: &str) -> Vec<Molecule> {
        let is = |own: &str| DrugNameMatch::same_identity(own, name);
        let own = |row: &&Molecule| row.pref_name.as_deref().is_some_and(is);
        let own: Vec<_> = self.rows.iter().filter(own).cloned().collect();
        if own.is_empty() {
            let states = |row: &&Molecule| row.synonyms().any(is);
            return self.rows.iter().filter(states).cloned().collect();
        }
        own
    }
    /// The molecules with this name of any kind, a trade name too.
    pub fn carrying(&self, name: &str) -> Vec<&Molecule> {
        self.rows.iter().filter(|row| row.carries(name)).collect()
    }
}

impl Molecule {
    /// Whether the molecule has this name, of any kind.
    pub fn carries(&self, name: &str) -> bool {
        let synonyms = self.molecule_synonyms.iter().flat_map(OneOrMany::as_slice);
        let synonyms = synonyms.filter_map(|own| own.molecule_synonym.as_deref());
        let mut names = self.pref_name.as_deref().into_iter().chain(synonyms);
        names.any(|own| DrugNameMatch::same_identity(own, name))
    }

    /// The preferred name, then the synonyms that aren't trade names.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.pref_name.as_deref().into_iter().chain(self.synonyms())
    }
    fn synonyms(&self) -> impl Iterator<Item = &str> {
        let synonyms = self.molecule_synonyms.iter();
        synonyms
            .flat_map(OneOrMany::as_slice)
            .filter(|own| own.syn_type.as_deref() != Some("TRADE_NAME"))
            .filter_map(|own| own.molecule_synonym.as_deref())
    }
    /// The molecule that it is a form of, where ChEMBL names another one.
    pub fn base(&self) -> Option<&str> {
        self.parent().filter(|parent| Some(*parent) != self.own())
    }
    /// The record's identifier, or the one of the molecule without its water.
    fn own(&self) -> Option<&str> {
        self.dry.as_deref().or(self.id.as_deref())
    }
    fn without_water(&self, rows: &[Self]) -> Option<Box<str>> {
        let parent = self
            .parent()
            .filter(|parent| Some(*parent) != self.id.as_deref())?;
        let parent = rows.iter().find(|row| row.id.as_deref() == Some(parent))?;
        let (own, of) = (self.parts(), parent.parts());
        let same = own.len() == of.len() && parent.holds(self);
        (!of.is_empty() && same).then(|| parent.id.clone())?
    }
    fn parent(&self) -> Option<&str> {
        let stated = self.molecule_hierarchy.as_ref();
        stated
            .and_then(|own| own.parent_chembl_id.as_deref())
            .or(self.id.as_deref())
    }
    fn active(&self) -> Option<&str> {
        self.molecule_hierarchy
            .as_ref()?
            .active_chembl_id
            .as_deref()
    }
    /// Whether both are one molecule, with or without water.
    pub fn is(&self, other: &Self) -> bool {
        self.own().is_some() && self.own() == other.own()
    }
    /// Whether ChEMBL states one as the other's parent or active molecule. One parent for both
    /// ties nothing: two salts of a drug can be two medicines.
    pub fn states(&self, other: &Self) -> bool {
        let of = |form: &Self, base: &Self| {
            base.own().is_some() && [form.parent(), form.active()].contains(&base.own())
        };
        of(self, other) || of(other, self)
    }
    /// Whether ChEMBL leaves open what the molecule is a form of: it is of a known type, its own
    /// parent, and no other molecule is named as the active one.
    pub fn silent(&self) -> bool {
        let id = self.own();
        id.is_some()
            && self.parent() == id
            && self.active().is_none_or(|active| Some(active) == id)
            && self.molecule_type.as_deref() != Some("Unknown")
    }
    /// Whether the base stands in this molecule as components of their own, as an acid's base does
    /// and an ester's doesn't. Water doesn't count.
    pub fn holds(&self, base: &Self) -> bool {
        let mut own = self.parts();
        let parts = base.parts();
        !parts.is_empty()
            && parts.into_iter().all(|part| {
                let found = own.iter().position(|component| *component == part);
                found.map(|at| own.swap_remove(at)).is_some()
            })
    }
    fn parts(&self) -> Vec<(String, String)> {
        let mut parts = self.components();
        parts.retain(|(formula, _)| formula != "H2O");
        parts
    }
    /// The formula and connections of each component, as the InChI standard writes them.
    fn components(&self) -> Vec<(String, String)> {
        let inchi = self.inchi.as_deref().unwrap_or_default();
        let mut layers = inchi.split('/').skip(1);
        let formulas = repeated(layers.next(), '.', "");
        let bonds = repeated(layers.find_map(|layer| layer.strip_prefix('c')), ';', "*");
        let bonds = bonds.into_iter().chain(std::iter::repeat_with(String::new));
        formulas.into_iter().zip(bonds).collect()
    }
    /// The isotopes that the structure states, with the hydrogens among them.
    pub fn isotopes(&self) -> Vec<&str> {
        let inchi = self.inchi.as_deref().unwrap_or_default();
        let mut layers = inchi.split('/').skip(2);
        let Some(atoms) = layers.find_map(|layer| layer.strip_prefix('i')) else {
            return Vec::new();
        };
        let hydrogens = layers.next().filter(|layer| layer.starts_with('h'));
        let mut found: Vec<_> = atoms
            .split(';')
            .chain(hydrogens)
            .map(|part| part.split_once('*').map_or(part, |(_, atoms)| atoms))
            .filter(|part| !part.is_empty())
            .collect();
        found.sort_unstable();
        found
    }
}

/// A layer's parts, each as often as the number before it says: `2ClH`, or `2*1-2`.
fn repeated(layer: Option<&str>, between: char, mark: &str) -> Vec<String> {
    let parts = layer.into_iter().flat_map(|layer| layer.split(between));
    parts
        .flat_map(|part| {
            let rest = part.trim_start_matches(|c: char| c.is_ascii_digit());
            let count = part.strip_suffix(rest).and_then(|count| count.parse().ok());
            match (count, rest.strip_prefix(mark)) {
                (Some(count), Some(rest)) => vec![rest.to_owned(); count],
                _ => vec![part.to_owned()],
            }
        })
        .collect()
}
