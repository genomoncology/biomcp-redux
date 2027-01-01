//! Compare MyVariant candidates with the alleles in ClinVar's own archive.
use crate::xml_element::Element;
use biodata::Build;
use biomcp_decode::BadReply;
use biomcp_types::VariantHeader;

/// What ClinVar's own description establishes on a shared reference.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Comparison {
    /// The record describes exactly this change.
    Same,
    /// This change is the reference on the other assembly.
    Paired,
    /// ClinVar's changed base is the reference on the requested assembly.
    Reference(biodata::Base),
    /// The record describes a different change or several changes.
    Other,
    /// The published forms do not settle the comparison.
    Unknown,
}

#[derive(Debug)]
pub(super) enum Allele {
    Several,
    Single {
        canonical: Option<String>,
        genomic: Vec<String>,
        substitutions: Vec<Substitution>,
    },
}

pub(super) fn subject(record: Element<'_>, kind: Option<&str>) -> Result<Option<Allele>, BadReply> {
    let mut alleles = record.children("SimpleAllele")?;
    for haplotype in record.children("Haplotype")? {
        alleles.extend(haplotype.children("SimpleAllele")?);
    }
    if kind == Some("Genotype") || record.child("Genotype")?.is_some() || alleles.len() > 1 {
        return Ok(Some(Allele::Several));
    }
    let [allele] = alleles.as_slice() else {
        return Ok(None);
    };
    let canonical = allele.value(&["CanonicalSPDI"])?;
    let mut genomic = Vec::new();
    if let Some(list) = allele.child("HGVSlist")? {
        for item in list.children("HGVS")? {
            if let Some(value) = item.value(&["NucleotideExpression", "Expression"])?
                && value.starts_with("NC_")
            {
                genomic.push(value.replace(":m.", ":g."));
            }
        }
    }
    let mut substitutions = Vec::new();
    if let Some(location) = allele.child("Location")? {
        for site in location.children("SequenceLocation")? {
            let Some(id) = site.attr("Accession")? else {
                continue;
            };
            // A deletion can have a left-aligned location and a right-aligned HGVS name.
            if kind == Some("Deletion")
                && let (Some(start), Some(stop)) = (site.attr("start")?, site.attr("stop")?)
            {
                genomic.push(format!("{id}:g.{start}_{stop}del"));
            }
            if let (Some(position), Some(reference), Some(alternate)) = (
                site.attr("positionVCF")?,
                site.attr("referenceAlleleVCF")?,
                site.attr("alternateAlleleVCF")?,
            ) && base(&reference) && base(&alternate)
            {
                substitutions.push(Substitution {
                    accession: id,
                    position,
                    reference,
                    alternate,
                });
            }
        }
    }
    Ok(Some(Allele::Single { canonical, genomic, substitutions }))
}

#[derive(Debug)]
pub(super) struct Substitution {
    accession: String,
    position: String,
    reference: String,
    alternate: String,
}

// For a T/T site, only C>T on the other assembly establishes the pair T>C.
fn on_build(
    sites: &[Substitution],
    change: Option<[&str; 4]>,
    native: &str,
    build: Build,
) -> Option<Comparison> {
    let (chromosome, edit) = native.split_once(":g.")?;
    let (Ok(chromosome), Ok((place, edit))) = (biodata::parse_chromosome(chromosome), position(edit))
    else {
        return None;
    };
    let accession = chromosome.accession(build).to_string();
    let (old, new) = edit.split_once('>')?;
    base(new).then_some(())?;
    let place = place.to_string();
    let site = sites
        .iter()
        .find(|s| s.accession == accession && s.position == place && s.reference == old)?;
    let other = match build {
        Build::GRCh38 => Build::GRCh37,
        _ => Build::GRCh38,
    };
    let sequence = chromosome.accession(other).to_string();
    let counterpart = sites.iter().find(|s| s.accession == sequence);
    if site.reference != site.alternate {
        return Some(if site.alternate != new {
            Comparison::Other
        } else if counterpart.is_some_and(|s| s.reference == new && s.alternate == new) {
            Comparison::Paired
        } else {
            Comparison::Same
        });
    }
    let (deleted, inserted) = if let Some(s) = counterpart {
        (s.reference.as_str(), s.alternate.as_str())
    } else {
        let [id, _, from, to] = change?;
        (id == sequence).then_some((from, to))?
    };
    (inserted == old && deleted != inserted && base(deleted)).then_some(())?;
    Some(if deleted == new {
        Comparison::Reference(biodata::Base::from_letter(inserted.chars().next()?)?)
    } else {
        Comparison::Other
    })
}

impl super::Assertions {
    /// Check a native substitution on its own build before trying other representations.
    pub fn compare(&self, row: &VariantHeader, index: Build) -> Comparison {
        use Comparison::{Other, Same, Unknown};
        let (Ok(Some(_)), Some(allele)) = (&self.archive, &self.allele) else {
            return Unknown;
        };
        let Allele::Single { canonical, genomic, substitutions } = allele else {
            return Other;
        };
        let change = canonical.as_deref().and_then(super::stated::spdi);
        if let Some(result) = on_build(substitutions, change, row.record.entry.id.as_str(), index) {
            return result;
        }
        for build in [Build::GRCh38, Build::GRCh37] {
            let mut result = Unknown;
            for rep in &row.identity.representations {
                let text = rep.expression.value().as_str();
                let source = (text == row.record.entry.id.as_str()).then_some(index);
                if rep.build().or(source) != Some(build) {
                    continue;
                }
                let locus = text.split_once(":g.").or_else(|| text.split_once(":m."));
                let Some((id, edit)) = locus else {
                    continue;
                };
                let accession = match biodata::parse_chromosome(id) {
                    Ok(chr) => chr.accession(build).to_string(),
                    Err(_) if id.starts_with("NC_") => id.to_owned(),
                    Err(_) => continue,
                };
                if edit.bytes().any(ambiguous) {
                    continue;
                }
                let name = format!("{accession}:g.{edit}");
                if genomic.contains(&name) {
                    return Same;
                }
                // Equal reference, position and deleted base but a different substitution.
                if let Some(site) = substitution_site(&name)
                    && genomic.iter().any(|v| substitution_site(v) == Some(site))
                {
                    result = Other;
                }
                if let Some([sequence, start, deleted, inserted]) = change
                    && sequence == accession
                    && deleted != inserted
                    && (deleted.is_empty() || dna(deleted))
                    && (inserted.is_empty() || dna(inserted))
                {
                    match makes(edit, start, deleted, inserted) {
                        Ok(true) => return Same,
                        Ok(false) => result = Other,
                        Err(Unread) => continue,
                    }
                }
            }
            if result == Other {
                return Other;
            }
        }
        Unknown
    }
}

fn substitution_site(name: &str) -> Option<&str> {
    let (site, alternate) = name.split_once('>')?;
    base(alternate).then_some(site)
}

/// The change is written in a form not read here, or lies outside the bases compared.
#[derive(Debug, PartialEq)]
struct Unread;

/// Whether a genomic change such as `117559592_117559594del` or `43124028CT[1]`, applied to the
/// reference bases that begin at `start`, makes `alternate`.
fn makes(notation: &str, start: &str, reference: &str, alternate: &str) -> Result<bool, Unread> {
    let start = start.parse::<i64>().map_err(|_| Unread)?;
    let within =
        |place: i64| usize::try_from(place.checked_sub(start).ok_or(Unread)?).map_err(|_| Unread);
    let (first, rest) = position(notation)?;
    let (last, edit) = match rest.strip_prefix('_') {
        Some(rest) => position(rest)?,
        None => (first, rest),
    };
    // A different length proves a different duplication even across a shifted repeat.
    let span = (last - first).checked_add(1).ok_or(Unread)?;
    let length = usize::try_from(span).map_err(|_| Unread)?;
    if edit == "dup" && alternate.len().checked_sub(reference.len()) != Some(length) {
        return Ok(false);
    }
    // An insertion stands between its two positions and replaces nothing.
    if let Some(bases) = edit.strip_prefix("ins").filter(|bases| dna(bases)) {
        let (before, after) = reference
            .split_at_checked(within(first)?)
            .filter(|_| length == 2)
            .ok_or(Unread)?;
        return Ok([before, bases, after].concat() == alternate);
    }
    let (from, mut to) = (within(first - 1)?, within(last)?);
    let replaced = reference.get(from..to).ok_or(Unread)?;
    let made = if edit == "del" {
        String::new()
    } else if edit == "dup" {
        replaced.repeat(2)
    } else if let Some(bases) = edit.strip_prefix("delins").filter(|bases| dna(bases)) {
        bases.to_owned()
    } else if let Some((old, new)) = edit.split_once('>') {
        if old != replaced || !dna(new) {
            return Err(Unread);
        }
        new.to_owned()
    } else {
        let units = repeats(edit, alternate.len())?;
        // One repeated unit states how many copies stand where all its copies stood.
        if let [(unit, _)] = units.as_slice() {
            let tail = reference.get(from..).ok_or(Unread)?;
            to = from + tail.len() - tail.trim_start_matches(unit).len();
        }
        units.into_iter().map(|(unit, n)| unit.repeat(n)).collect()
    };
    let before = reference.get(..from).ok_or(Unread)?;
    let after = reference.get(to..).ok_or(Unread)?;
    Ok([before, &made, after].concat() == alternate)
}

fn position(text: &str) -> Result<(i64, &str), Unread> {
    let rest = text.trim_start_matches(|c: char| c.is_ascii_digit());
    let number = text.strip_suffix(rest).ok_or(Unread)?;
    Ok((number.parse().map_err(|_| Unread)?, rest))
}

/// The units of `CT[3]` or `C[4]GCC[1]` with their counts, none longer than `most` bases.
fn repeats(mut edit: &str, most: usize) -> Result<Vec<(&str, usize)>, Unread> {
    let mut units = Vec::new();
    while !edit.is_empty() {
        let (unit, rest) = edit.split_once('[').ok_or(Unread)?;
        let (count, rest) = rest.split_once(']').ok_or(Unread)?;
        let count = count.parse::<usize>().map_err(|_| Unread)?;
        if !dna(unit) || count > most / unit.len() {
            return Err(Unread);
        }
        units.push((unit, count));
        edit = rest;
    }
    Ok(units)
}

fn ambiguous(base: u8) -> bool {
    base.is_ascii_uppercase() && !b"ACGT".contains(&base)
}

fn base(value: &str) -> bool {
    value.len() == 1 && dna(value)
}
fn dna(bases: &str) -> bool {
    !bases.is_empty() && bases.bytes().all(|base| b"ACGT".contains(&base))
}
