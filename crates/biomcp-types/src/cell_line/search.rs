//! Checked cell-line command input, separate from the unchanged literal-search reply query.
use super::query::{check_search_limit, default_limit};
use super::{CellLineSearch, CellLineVariationMatch};
use crate::Paged;
use crate::QueryInvalid;
use crate::query::ProteinQuery;
use biodata::hgvs::{self, Change, Hgvs, ProteinChange};
use biodata::{Residue, Text};
use serde::{Deserialize, Serialize};
/// One native cell line search with optional text, species, disease, variation and derived-line filters.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "CommandFields")]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(with = "CommandFields", extend(
    "anyOf" = [{"required":["query"]},{"required":["species"]},{"required":["disease"]},
    {"required":["gene"]},{"required":["mutation"]},{"required":["protein"]}]
)))]
pub struct CellLineSearchCommand(CommandFields);
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
struct CommandFields {
    /// Literal source query from the positional argument.
    #[serde(
        default,
        deserialize_with = "crate::query::present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "Text", extend("x-positional" = 0)))]
    query: Option<Text>,
    /// Native page size.
    #[serde(default = "default_limit")]
    #[cfg_attr(feature = "schema", schemars(range(min = 1, max = 25)))]
    limit: u32,
    /// Native start offset.
    #[serde(default)]
    offset: u32,
    /// Cellosaurus species: NCBI Taxonomy name or ID (for example Homo sapiens or 9606).
    #[serde(
        default,
        deserialize_with = "crate::query::present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "Text"))]
    species: Option<Text>,
    /// Cellosaurus disease: NCIt name or ID, such as Melanoma or C3224 (melanoma); a name matches as a phrase, without narrower NCIt diseases.
    #[serde(
        default,
        deserialize_with = "crate::query::present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "Text"))]
    disease: Option<Text>,
    /// Gene name or ID. Match by HGNC ID. Names also match variants without an HGNC ID by approved symbol.
    #[serde(
        default,
        deserialize_with = "crate::query::present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "Text"))]
    gene: Option<Text>,
    /// Protein change in one- or three-letter code (V600E, p.Phe508del), or other variation text as Cellosaurus writes it (Ex19del).
    #[serde(
        default,
        deserialize_with = "crate::query::present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "Text"))]
    mutation: Option<Text>,
    /// Protein change, sent in the source's spelling (G12D is sent as p.Gly12Asp).
    #[serde(
        default,
        deserialize_with = "crate::query::present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "ProteinQuery"))]
    protein: Option<ProteinQuery>,
    /// Leave out lines derived from a parent line; needs another search term.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    exclude_derived: bool,
}
crate::query::validation::checked_query!(CellLineSearchCommand, CommandFields);
impl TryFrom<CommandFields> for CellLineSearchCommand {
    type Error = QueryInvalid;
    fn try_from(v: CommandFields) -> Result<Self, Self::Error> {
        check_search_limit(v.limit)?;
        if v.query.is_none()
            && v.species.is_none()
            && v.disease.is_none()
            && v.gene.is_none()
            && v.mutation.is_none()
            && v.protein.is_none()
        {
            return Err(QueryInvalid::new(&[
                "query", "species", "disease", "gene", "mutation", "protein",
            ]));
        }
        Ok(Self(v))
    }
}
impl CellLineSearchCommand {
    /// `--disease` takes Cellosaurus's own disease names; the disease alone says whether
    /// Cellosaurus has the word.
    pub fn source_words(&self) -> Vec<crate::SourceWord<'_>> {
        let check = || {
            let alone = Self(CommandFields {
                query: None,
                limit: 1,
                offset: 0,
                species: None,
                disease: self.0.disease.clone(),
                gene: None,
                mutation: None,
                protein: None,
                exclude_derived: false,
            });
            let mut asked = self.0.clone();
            (asked.limit, asked.offset) = (1, 0);
            let already = asked == alone.0;
            crate::WordCheck::alone(Some(crate::Request::SearchCellLine(alone)), already)
        };
        let source = crate::Source::Cellosaurus;
        crate::SourceWord::asked("disease", self.0.disease.as_ref(), source, check)
            .into_iter()
            .collect()
    }
    /// Literal checked search text.
    pub fn query(&self) -> Option<&Text> {
        self.0.query.as_ref()
    }
    /// Native species name or taxonomy identifier.
    pub fn species(&self) -> Option<&Text> {
        self.0.species.as_ref()
    }
    /// Native NCIt disease name or identifier.
    pub fn disease(&self) -> Option<&Text> {
        self.0.disease.as_ref()
    }
    /// Source sequence variation gene text.
    pub fn gene(&self) -> Option<&Text> {
        self.0.gene.as_ref()
    }
    /// The same search under another gene, such as the approved symbol HGNC gives an alias.
    pub fn with_gene(&self, gene: &biodata::GeneSymbol) -> Self {
        let mut q = self.clone();
        if let Ok(text) = Text::new(gene.as_str()) {
            q.0.gene = Some(text);
        }
        q
    }
    /// Mutation terms that must all match, each with the spellings that count as a match. The
    /// bare text is asked only as typed: E2A also names a fusion, and C228T a DNA change.
    pub fn mutation_terms(&self) -> Vec<Vec<Text>> {
        let mutation = self.0.mutation.as_ref().map(|typed| {
            let mut all = vec![typed.clone()];
            all.extend(
                protein_change(typed.as_str())
                    .iter()
                    .flat_map(spellings)
                    .filter(|text| !text.as_str().eq_ignore_ascii_case(typed.as_str())),
            );
            all
        });
        let protein = self.0.protein.as_ref().and_then(|protein| {
            let [.., source] = protein.forms();
            match protein_change(&source) {
                Some(change) => Some(spellings(&change)),
                None => Some(vec![Text::new(&source).ok()?]),
            }
        });
        mutation.into_iter().chain(protein).collect()
    }
    /// The same search with `*` for an X that older papers write for a stop (G542X).
    /// HGVS keeps X for an unknown residue, so the typed text is not read as a stop.
    pub fn stop_spelling(&self) -> Option<Self> {
        let parsed = parse_protein(self.0.mutation.as_ref()?.as_str())?;
        let ProteinChange::Substitution {
            site,
            to: Residue::Xaa,
        } = parsed
        else {
            return None;
        };
        let stop = format!("{site:#}*");
        protein_change(&stop)?;
        let mut q = self.restart();
        q.0.mutation = Some(Text::new(&stop).ok()?);
        Some(q)
    }
    /// What the found or missing lines of a typed change don't show. One sentence, with the
    /// option that leaves the answer partial, if any; such an option speaks first.
    pub fn mutation_caution(&self, found: bool) -> Option<(String, Option<Text>)> {
        let mutation = self.0.mutation.as_ref().and_then(|typed| {
            let stop = self.stop_spelling().filter(|_| !found);
            if let Some(stop) = stop.and_then(|q| q.0.mutation) {
                return Some((
                    format!(
                        "Older papers write a stop as X, but HGVS keeps X for an unknown residue, \
                        so Cellosaurus searched {typed} as typed. For a stop, search {stop}."
                    ),
                    Some(biodata::text!("/query/mutation")),
                ));
            }
            let typed = typed.as_str();
            let stated = typed.to_ascii_lowercase().starts_with("p.");
            caution(typed, stated, found, biodata::text!("/query/mutation"))
        });
        let protein = self.0.protein.as_ref().and_then(|typed| {
            caution(
                &typed.to_string(),
                true,
                found,
                biodata::text!("/query/protein"),
            )
        });
        match (mutation, protein) {
            (Some(one), Some(two)) if one.1.is_none() && two.1.is_some() => Some(two),
            (one, two) => one.or(two),
        }
    }
    /// Whether the source query leaves out lines with a recorded parent.
    pub fn exclude_derived(&self) -> bool {
        self.0.exclude_derived
    }
    /// What a variation filter asked the source to match, if any.
    pub fn variation_match(&self) -> Option<CellLineVariationMatch> {
        let terms: Vec<Text> = self
            .gene()
            .cloned()
            .into_iter()
            .chain(self.mutation_terms().into_iter().flatten())
            .collect();
        (!terms.is_empty()).then(|| {
            let mut matched = CellLineVariationMatch::new(terms);
            matched.note = format!("{}{}", matched.note, self.mutation_reading()).into();
            matched
        })
    }
    /// How each typed protein change was read.
    fn mutation_reading(&self) -> String {
        let mutation = self.0.mutation.as_ref().map(ToString::to_string);
        let protein = self.0.protein.as_ref().map(ToString::to_string);
        mutation
            .into_iter()
            .chain(protein)
            .filter_map(|typed| {
                let source = source_spelling(&protein_change(&typed)?);
                Some(format!(
                    " BioMCP read {typed} as the protein change {source}; any of its spellings \
                    counts as the same term."
                ))
            })
            .collect()
    }
    /// Explain the same alternatives that the source searched.
    pub fn gene_variation_match(
        &self,
        hgnc: biodata::HgncId,
        label: Option<&biodata::GeneSymbol>,
    ) -> Option<CellLineVariationMatch> {
        let mut terms = vec![Text::new(&hgnc.to_string()).ok()?];
        let mut note = format!("Cellosaurus matched variants by {hgnc}.");
        if let Some(symbol) = label {
            terms.push(Text::new(symbol.as_str()).ok()?);
            note.push_str(&format!(
                " Variants without an HGNC ID were matched by gene label ({symbol})."
            ));
        }
        note.push_str(" Gene matches include None_reported entries.");
        let mutations = self.mutation_terms();
        if !mutations.is_empty() {
            terms.extend(mutations.into_iter().flatten());
            note.push_str(
                " Mutation terms match variation text and may occur on separate variants. \
                Each row shows only variants matching the gene and all mutation terms.",
            );
            note.push_str(&self.mutation_reading());
        }
        Some(CellLineVariationMatch {
            terms: terms.into(),
            note: note.into(),
        })
    }
    /// Native page size.
    pub fn limit(&self) -> u32 {
        self.0.limit
    }
    /// Native start offset.
    pub fn offset(&self) -> u32 {
        self.0.offset
    }
}
/// A protein change as the HGVS parser reads it, with or without `p.`. Small letters are tried
/// once in capitals, which only one-letter code survives.
fn parse_protein(typed: &str) -> Option<ProteinChange> {
    let body = typed
        .strip_prefix("p.")
        .or_else(|| typed.strip_prefix("P."))
        .unwrap_or(typed);
    let read = |body: &str| match hgvs::parse(&format!("p.{body}")).outcome {
        biodata::Outcome::Parsed(Hgvs {
            change: Change::Protein(change),
            ..
        }) => Some(change),
        _ => None,
    };
    read(body).or_else(|| read(&body.to_ascii_uppercase()))
}
/// A typed protein change. Cellosaurus never writes HGVS's `=`, `?` and `0`, nor Xaa, which a
/// typed X is read as, so those are not read.
fn protein_change(typed: &str) -> Option<ProteinChange> {
    parse_protein(typed).filter(|change| {
        !matches!(
            change,
            ProteinChange::Same(_) | ProteinChange::Unknown(_) | ProteinChange::NoProtein
        ) && !change.to_string().contains("Xaa")
    })
}
/// The spellings Cellosaurus uses for one change: p.Gly12Cys on most lines, p.G12C on a few.
fn spellings(change: &ProteinChange) -> Vec<Text> {
    [format!("p.{change:#}"), source_spelling(change)]
        .iter()
        .filter_map(|text| Text::new(text).ok())
        .collect()
}
/// How Cellosaurus 57.0 writes each kind was counted over its whole list (1752). Only frameshifts
/// mix two forms at one residue; for the other kinds a line that is found shows the form.
fn caution(typed: &str, stated: bool, found: bool, at: Text) -> Option<(String, Option<Text>)> {
    use ProteinChange::{Deletion, Frameshift, Substitution};
    let partial = |message: &str| Some((message.to_owned(), Some(at.clone())));
    match protein_change(typed) {
        None if found && !stated => None,
        None => partial(&format!(
            "BioMCP did not read {typed} as a protein change, such as V600E or F508del, so \
            Cellosaurus searched only that text. --mutation also takes its own words, such as \
            Ex19del."
        )),
        Some(Frameshift { .. }) => partial(
            "Cellosaurus writes a frameshift with or without its new residue (p.Gln136Profs*13, \
            p.Gln136fs*13), so lines under the other form can be missing.",
        ),
        Some(_) if found => None,
        Some(Substitution {
            to: Residue::Ter, ..
        }) => partial(
            "Cellosaurus writes some stops as a frameshift (p.Cys1200Terfs), so lines under that \
            form can be missing.",
        ),
        Some(Substitution { .. }) => Some((
            "Cellosaurus counts residues from the first methionine, so an older number, \
                as in histone H3 K27M, is one higher there (p.Lys28Met)."
                .to_owned(),
            None,
        )),
        Some(Deletion(range)) if range.end.is_none() => None,
        Some(_) => partial(
            "Cellosaurus writes some changes of this kind another way, with residues or a count \
            (p.Ala767_Val769dupAlaSerVal, p.Thr738_Arg775del38), so lines under that form can be \
            missing.",
        ),
    }
}
/// Cellosaurus writes a stop as Ter (`p.Arg213Ter`), but as `*` before the distance to it
/// (`p.Lys437Argfs*5`, `p.Ter143Glnext*32`). HGVS allows both.
fn source_spelling(change: &ProteinChange) -> String {
    format!("p.{change}")
        .replace("fsTer", "fs*")
        .replace("extTer", "ext*")
}
impl crate::Paged for CellLineSearchCommand {
    type Offset = u32;
    fn set_page_offset(&mut self, offset: Self::Offset) {
        self.0.offset = offset;
    }
}

impl CellLineSearchCommand {
    /// Keep the original response contract for commands without filters.
    pub fn unfiltered(&self) -> Option<CellLineSearch> {
        if self.species().is_some()
            || self.disease().is_some()
            || self.variation_match().is_some()
            || self.exclude_derived()
        {
            return None;
        }
        self.query()
            .map(|query| CellLineSearch::from_parts(query.clone(), self.limit(), self.offset()))
    }
}
