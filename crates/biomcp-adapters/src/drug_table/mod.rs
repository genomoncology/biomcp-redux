//! Which drug a name means, from the table that ships with the program.
//! `scripts/drug_table.py` holds every rule and builds `table.zip`; this module only looks up.
mod substance;
use std::{collections::HashMap, io::Read as _};
pub use substance::Substance;
use substance::number;

/// What a name means in one reading.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// One drug, or the drugs in a combination or a brand.
    Drug,
    /// A group of drugs, such as insulin.
    Group,
    /// A drug target that isn't a drug, such as KRAS.
    Protein,
}

/// The source of a reading and the kind of name it has there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Said {
    /// FDA substances: an official name.
    FdaOfficialName,
    /// FDA substances: a common name.
    FdaCommonName,
    /// FDA substances: a code.
    FdaCode,
    /// FDA substances: a target's name.
    FdaTarget,
    /// NCI Thesaurus: a synonym.
    Ncit,
    /// `RxNorm`: an ingredient or one of its forms.
    RxNorm,
    /// `RxNorm`: a brand of one ingredient.
    RxNormBrand,
    /// `RxNorm`: the contents of a branded product or pack.
    RxNormProduct,
    /// FDA's directory of drugs on sale.
    Ndc,
    /// FDA's approved drugs.
    DrugsFda,
    /// EMA's list of medicines.
    Ema,
}

/// One meaning of a name. Several stand side by side where the sources disagree.
#[derive(Debug, Clone)]
pub struct Reading {
    /// Whether the name means drugs, a group or a protein.
    pub kind: Kind,
    /// Who says so.
    pub said: Vec<Said>,
    /// The product lists have only longer brands that begin with the name.
    pub longer_brand: bool,
    /// The source gives the brand's contents only in part.
    pub partial: bool,
    /// The drugs: several for a combination.
    pub parts: Vec<Part>,
}

/// One drug of a reading.
#[derive(Debug, Clone)]
pub struct Part {
    /// The drug, unless no source numbers it.
    pub drug: Option<Substance>,
    /// The drug's name, or the ingredient in the product list's own words.
    pub name: &'static str,
    /// The forms that the name asks for, such as a salt or an ester; none for the drug itself.
    pub forms: Vec<&'static str>,
}

/// A publisher's file behind the table.
#[derive(Debug, Clone, Copy)]
pub struct SourceFile {
    /// The day of the file.
    pub date: &'static str,
    /// The credit that every copy carries.
    pub credit: &'static str,
}

/// The shipped table can't be read, which its test rules out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unreadable;

impl std::fmt::Display for Unreadable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("drug_table.unreadable")
    }
}
impl std::error::Error for Unreadable {}

/// The table's three sections, as `text` in `scripts/drug_table.py` describes them.
#[derive(Debug)]
struct Table {
    substances: Vec<&'static str>,
    names: HashMap<&'static str, Named>,
}

#[derive(Debug, Clone, Copy)]
enum Named {
    /// One substance, and how the sources say it.
    Alone(&'static str, Substance),
    /// Every reading.
    Others(&'static str),
}

fn table() -> Result<&'static Table, Unreadable> {
    #[expect(
        clippy::disallowed_types,
        reason = "Unpack the shipped table once, at the first name asked"
    )]
    static TABLE: std::sync::LazyLock<Result<Table, Unreadable>> =
        std::sync::LazyLock::new(|| load().map_err(|_| Unreadable));
    TABLE.as_ref().map_err(|unreadable| *unreadable)
}

fn load() -> Result<Table, Box<dyn std::error::Error>> {
    let file = std::io::Cursor::new(include_bytes!("table.zip"));
    let mut text = String::new();
    let mut archive = zip::ZipArchive::new(file)?;
    archive.by_index(0)?.read_to_string(&mut text)?;
    let text: &'static str = text.leak();
    let mut sections = text.split("\n\u{c}\n");
    let mut section = || sections.next().ok_or(Unreadable);
    let substances = section()?.split('\n').collect();
    let mut names = HashMap::new();
    for (row, line) in section()?.split('\n').enumerate() {
        for cell in line.split('\t') {
            let (how, keys) = cell.split_once(' ').unwrap_or_default();
            let named = Named::Alone(how, Substance::at(row));
            names.extend(keys.split(' ').map(|key| (key, named)));
        }
    }
    let others = section()?.split('\n');
    names.extend(others.filter_map(|line| {
        let (key, readings) = line.split_once('\t')?;
        Some((key, Named::Others(readings)))
    }));
    names.remove("");
    Ok(Table { substances, names })
}

/// The files behind the table, with their dates and credits.
pub fn sources() -> impl Iterator<Item = SourceFile> {
    include_str!("sources.tsv").lines().filter_map(|line| {
        let mut cells = line.split('\t').skip(1);
        Some(SourceFile {
            date: cells.next()?,
            credit: cells.next()?,
        })
    })
}

/// Every meaning of a typed name; none when no source knows it.
/// Capitals, hyphens and spaces don't count, and no spelling is corrected.
pub fn lookup(name: &str) -> Result<Vec<Reading>, Unreadable> {
    let table = table()?;
    let words = spelling(name);
    // Official names of two drugs that differ only in a space have a line each.
    let named = table
        .names
        .get(&*words)
        .or_else(|| table.names.get(&*words.replace(' ', "")));
    Ok(match named {
        None => Vec::new(),
        Some(Named::Alone(how, form)) => vec![table.reading(how, [(Some(*form), "")])],
        Some(Named::Others(cells)) => cells
            .split('\t')
            .map(|cell| {
                let (how, items) = cell.split_once(' ').unwrap_or_default();
                let items = items.split('|').map(|item| {
                    let (row, words) = item.split_once('=').unwrap_or((item, ""));
                    (number(row), words)
                });
                table.reading(how, items)
            })
            .collect(),
    })
}

/// `spelling` in `scripts/drug_table.py`; a test holds the two together over every name.
fn spelling(name: &str) -> String {
    let name = name.replace("(+/-)", "±").replace("(-)", "−");
    let counts = |c: char| c.is_alphanumeric() || matches!(c, '+' | '±' | '−');
    let lower = name.to_lowercase();
    let words = lower.split(|c| !counts(c)).filter(|word| !word.is_empty());
    words.collect::<Vec<_>>().join(" ")
}

impl Table {
    fn cell(&self, substance: Substance, column: usize) -> &'static str {
        let line = self.substances.get(substance.row()).copied();
        line.and_then(|line| line.split('\t').nth(column))
            .unwrap_or_default()
    }

    fn reading(
        &self,
        how: &str,
        items: impl IntoIterator<Item = (Option<Substance>, &'static str)>,
    ) -> Reading {
        let mut parts = Vec::<Part>::new();
        for (form, words) in items {
            let drug = form.map(|form| number(self.cell(form, 2)).unwrap_or(form));
            let name = drug.map_or(words, |drug| self.cell(drug, 1));
            // A form has a name of its own: RxNorm's words, or another row than the drug's.
            let own = form.filter(|_| form != drug).map(|form| self.cell(form, 1));
            let own = drug.and(Some(words).filter(|words| !words.is_empty()).or(own));
            match parts
                .iter_mut()
                .find(|part| part.name == name && part.drug == drug)
            {
                Some(part) => part.forms.extend(own),
                None => parts.push(Part {
                    drug,
                    name,
                    forms: own.into_iter().collect(),
                }),
            }
        }
        let group = |part: &Part| part.drug.is_some_and(|drug| !self.cell(drug, 9).is_empty());
        Reading {
            kind: match how {
                "t" => Kind::Protein,
                _ if parts.iter().all(group) => Kind::Group,
                _ => Kind::Drug,
            },
            said: how.chars().filter_map(said).collect(),
            longer_brand: how.contains('+'),
            partial: how.contains('!'),
            parts,
        }
    }
}

/// The letters that `KINDS`, `LISTS` and the readings of `scripts/drug_table.py` write.
fn said(letter: char) -> Option<Said> {
    Some(match letter {
        'o' => Said::FdaOfficialName,
        'c' => Said::FdaCommonName,
        'd' => Said::FdaCode,
        't' => Said::FdaTarget,
        'n' => Said::Ncit,
        'r' => Said::RxNorm,
        'b' => Said::RxNormBrand,
        'P' => Said::RxNormProduct,
        'N' => Said::Ndc,
        'D' => Said::DrugsFda,
        'E' => Said::Ema,
        _ => return None,
    })
}
