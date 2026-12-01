use super::ProteinQuery;
use super::gene::{QueryInvalid, present};
use crate::chromosome::parse_named_chromosome;
use crate::{Build, GeneSymbol, Text, text_value};
use biodata::CodingChange;
use serde::{Deserialize, Serialize};
use std::{fmt, str::FromStr};
const MAX_FILTER_CHARS: usize = 256;
biodata::wire_enum! {
    /// The source-native query language exposed by variant search.
    VariantSearchSource {
        /// MyVariant.info candidate discovery.
        Myvariant => "myvariant",
        /// ClinVar variation records by gene.
        Clinvar => "clinvar",
    }
}
biodata::wire_enum! {
    /// Source-proven component fields supported by the presence filter.
    VariantSearchField {
        /// Presence of MyVariant's ClinVar variant identifier, without interpreting its assertions.
        Clinvar => "clinvar",
    }
}
/// One-based inclusive primary-chromosome region, using MyVariant's spelling.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VariantRegion {
    chromosome: String,
    start: u32,
    end: u32,
}
impl FromStr for VariantRegion {
    type Err = QueryInvalid;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let (chromosome, bounds) = value
            .split_once(':')
            .ok_or_else(|| QueryInvalid::new(&["region"]))?;
        let chromosome =
            parse_named_chromosome(chromosome).ok_or_else(|| QueryInvalid::new(&["region"]))?;
        let (start, end) = bounds
            .split_once('-')
            .ok_or_else(|| QueryInvalid::new(&["region"]))?;
        let position = |v: &str| {
            if v.starts_with('0') {
                return Err(QueryInvalid::new(&["region"]));
            }
            if !v.bytes().all(|b| b.is_ascii_digit()) {
                return Err(QueryInvalid::new(&["region"]));
            }
            v.parse::<u32>().map_err(|_| QueryInvalid::new(&["region"]))
        };
        let (start, end) = (position(start)?, position(end)?);
        if start > end {
            return Err(QueryInvalid::new(&["region"]));
        }
        Ok(Self {
            chromosome: chromosome.name(),
            start,
            end,
        })
    }
}
impl VariantRegion {
    /// Canonical chromosome without the `chr` prefix, then the inclusive start and end.
    pub fn bounds(&self) -> (&str, u32, u32) {
        (&self.chromosome, self.start, self.end)
    }
}
impl fmt::Display for VariantRegion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "chr{}:{}-{}", self.chromosome, self.start, self.end)
    }
}
text_value!(
    VariantRegion,
    "VariantRegion",
    format!(
        "^(chr)?([1-9]|1[0-9]|2[0-2]|X|Y|M|MT):{}-{}$",
        biodata::schema_pattern::decimal(u32::MAX.into()),
        biodata::schema_pattern::decimal(u32::MAX.into())
    ),
    "Primary-chromosome region. The parser additionally requires the end to be at least the start."
);

/// Explicit MyVariant query text, preserving surrounding whitespace and source syntax.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MyVariantQuery(Box<str>);
impl FromStr for MyVariantQuery {
    type Err = QueryInvalid;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let maximum = crate::VariantInput::MAX_BYTES * 2 + "_id:\"\"".len();
        if value.trim().is_empty() || value.len() > maximum || value.chars().any(char::is_control) {
            return Err(QueryInvalid::new(&["query"]));
        }
        Ok(Self(value.into()))
    }
}
impl fmt::Display for MyVariantQuery {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
text_value!(
    MyVariantQuery,
    "MyVariantQuery",
    {
        let maximum = crate::VariantInput::MAX_BYTES * 2 + "_id:\"\"".len();
        let whitespace = biodata::schema_pattern::WHITESPACE;
        format!(r"^(?![{whitespace}]*$)[^\x00-\x1f\x7f-\x9f]{{1,{maximum}}}$")
    },
    "Explicit MyVariant query text. The schema limits Unicode character count; the parser additionally limits UTF-8 byte count to the same maximum."
);
/// Discover source candidates by checked selectors or a gene and protein phrase such as BRAF V600E.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "Fields")]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(with = "Fields", extend("anyOf" = [
    {"required":["gene","source"]},
    {"required":["gene","protein"]},
    {"required":["gene","coding"]},
    {"required":["region","build"]},
    {"required":["query"]}
])))]
pub struct VariantSearch(Fields);
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
struct Fields {
    /// Gene symbol for a change selector or a ClinVar gene listing.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "GeneSymbol"))]
    gene: Option<GeneSymbol>,
    /// Explicit substitution or synonymous change using checked amino-acid codes.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "ProteinQuery"))]
    protein: Option<ProteinQuery>,
    /// Coding HGVS change searched literally in ClinVar with --gene, without choosing a transcript.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "CodingChange"))]
    coding: Option<CodingChange>,
    /// Exact one-based inclusive MyVariant region, such as chr7:55259500-55259600; requires --build.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "VariantRegion"))]
    region: Option<VariantRegion>,
    #[doc = " Gene and protein shorthand such as BRAF V600E. With --source myvariant this is \
        raw MyVariant text, passed and echoed unchanged when component policy allows."]
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "MyVariantQuery"))]
    query: Option<MyVariantQuery>,
    /// MyVariant assembly. Default GRCh38. Required for regions.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "Build"))]
    build: Option<Build>,
    /// Use clinvar with --gene to list VCVs. Use myvariant for raw queries.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "VariantSearchSource"))]
    source: Option<VariantSearchSource>,
    /// Published review status phrase. ClinVar uses its native index; MyVariant requires a protein or region selector.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "Text", length(max = MAX_FILTER_CHARS)))]
    review_status: Option<Text>,
    /// ClinVar germline classification property, such as pathogenic or uncertain significance. Requires --source clinvar.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "Text", length(max = MAX_FILTER_CHARS)))]
    classification: Option<Text>,
    /// Literal MyVariant clinvar.rcv.conditions.name phrase; source text is not a local diagnosis. Requires a declared protein or region selector.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "Text", length(max = MAX_FILTER_CHARS)))]
    condition: Option<Text>,
    /// Require the selected component's identifier field. Only source-proven mappings are offered.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "VariantSearchField"))]
    has: Option<VariantSearchField>,
    /// Native candidates per page, default 10, maximum 100; all candidates remain candidates.
    #[serde(default = "default_limit")]
    #[cfg_attr(feature = "schema", schemars(range(min = 1, max = crate::SEARCH_PAGE_MAX)))]
    limit: u32,
    /// Native offset within this command's bounded result window; larger native totals remain visible.
    #[serde(default)]
    #[cfg_attr(feature = "schema", schemars(range(max = VariantSearch::MAX_RESULTS - 1)))]
    offset: u32,
}
fn default_limit() -> u32 {
    10
}
crate::query::validation::checked_query!(VariantSearch, Fields);
impl TryFrom<Fields> for VariantSearch {
    type Error = QueryInvalid;
    fn try_from(mut f: Fields) -> Result<Self, Self::Error> {
        f.resolve_shorthand();
        let clinvar = f.source == Some(VariantSearchSource::Clinvar);
        if clinvar {
            f.validate_clinvar()?;
        } else if f.classification.is_some() {
            return Err(QueryInvalid::new(&["classification", "source"]));
        }
        let protein = f.gene.is_some()
            && f.protein.is_some()
            && f.coding.is_none()
            && f.region.is_none()
            && f.query.is_none()
            && (!f.protein.as_ref().is_some_and(ProteinQuery::is_synonymous)
                || (f.build.is_none() && f.source.is_none() && !f.filtered()));
        let coding = f.gene.is_some()
            && f.coding.is_some()
            && f.protein.is_none()
            && f.region.is_none()
            && f.query.is_none()
            && f.build.is_none()
            && f.source.is_none()
            && !f.filtered();
        let region = f.region.is_some()
            && f.build.is_some()
            && f.gene.is_none()
            && f.protein.is_none()
            && f.coding.is_none()
            && f.query.is_none();
        let raw = f.query.is_some()
            && f.source.is_some()
            && f.gene.is_none()
            && f.protein.is_none()
            && f.coding.is_none()
            && f.region.is_none();
        if !(protein || coding || region || raw) && f.query.is_some() {
            // Name the raw query the caller typed, not a gene selector it never passed.
            return Err(QueryInvalid::new(&[
                "query", "source", "gene", "protein", "coding", "region", "build",
            ])
            .with_message(crate::ErrorMessage::VariantRawQuery));
        }
        if !(clinvar || protein || coding || region || raw) {
            return Err(QueryInvalid::new(&[
                "gene", "protein", "coding", "region", "build", "query", "source",
            ]));
        }
        if !(1..=crate::SEARCH_PAGE_MAX).contains(&f.limit) {
            return Err(QueryInvalid::new(&["limit"]));
        }
        if f.offset >= Self::MAX_RESULTS {
            return Err(QueryInvalid::new(&["offset"]));
        }
        if raw && f.filtered() {
            return Err(QueryInvalid::new(&[
                "query",
                "review_status",
                "condition",
                "has",
            ]));
        }
        if [&f.review_status, &f.condition]
            .into_iter()
            .flatten()
            .any(|v| {
                v.as_str().chars().count() > MAX_FILTER_CHARS
                    || v.as_str().chars().any(char::is_control)
            })
        {
            return Err(QueryInvalid::new(&["review_status", "condition"]));
        }
        Ok(Self(f))
    }
}
/// Parse two checked tokens. A phrase never guesses a gene or amino-acid spelling.
pub(super) fn parse_shorthand(value: &str) -> Option<(GeneSymbol, ProteinQuery)> {
    let (gene, protein) = shorthand_words(value)?;
    let protein = protein.parse::<ProteinQuery>().ok()?;
    (!protein.is_synonymous()).then_some((gene.parse().ok()?, protein))
}

fn shorthand_words(value: &str) -> Option<(&str, &str)> {
    if value.len() > crate::VariantInput::MAX_BYTES
        || !value.bytes().all(|b| b.is_ascii_graphic() || b == b' ')
    {
        return None;
    }
    let mut words = value.split_ascii_whitespace();
    let gene = words.next()?;
    let protein = words.next()?;
    words.next().is_none().then_some((gene, protein))
}

impl VariantSearch {
    /// Checked positional shorthand as the two original selector words.
    pub fn shorthand_fields(value: &str) -> Option<(&str, &str)> {
        parse_shorthand(value)?;
        shorthand_words(value)
    }

    pub(super) fn for_shorthand(
        gene: GeneSymbol,
        protein: ProteinQuery,
        build: Option<Build>,
        limit: u32,
        offset: u32,
    ) -> Option<Self> {
        Self::try_from(Fields {
            gene: Some(gene),
            protein: Some(protein),
            coding: None,
            region: None,
            query: None,
            build,
            source: None,
            review_status: None,
            classification: None,
            condition: None,
            has: None,
            limit,
            offset,
        })
        .ok()
    }
    /// Inspect one unchanged source record on the index that returned it.
    /// <https://docs.myvariant.info/en/latest/doc/variant_query_service.html#fielded-queries>
    pub fn source_record(
        id: &crate::VariantInput,
        build: Option<Build>,
    ) -> Result<Self, QueryInvalid> {
        Self::try_from(Fields {
            gene: None,
            protein: None,
            coding: None,
            region: None,
            build,
            query: Some(format!("_id:\"{}\"", literal(id.as_str())).parse()?),
            source: Some(VariantSearchSource::Myvariant),
            review_status: None,
            classification: None,
            condition: None,
            has: None,
            limit: default_limit(),
            offset: 0,
        })
    }
    /// Maximum native result window this command retrieves; larger totals are disclosed.
    pub const MAX_RESULTS: u32 = 10_000;
    /// Whether this search requires the independently controlled ClinVar component.
    pub fn uses_clinvar_filters(&self) -> bool {
        !self.clinvar_gene_listing() && self.0.filtered()
    }
    /// Whether the caller selected opaque source syntax rather than declared selectors.
    pub fn raw_query(&self) -> bool {
        self.0.query.is_some()
    }
    /// Whether the declared selector searches SnpEff's gene and protein fields.
    pub fn uses_protein_selector(&self) -> bool {
        self.0.protein.as_ref().is_some_and(|p| !p.is_synonymous())
    }
    /// Whether the caller selected a native ClinVar search.
    pub fn uses_clinvar_selector(&self) -> bool {
        self.clinvar_gene_listing() || self.0.coding.is_some() || self.uses_synonymous_selector()
    }
    /// Whether ClinVar candidates need an explicit unchanged protein residue.
    pub fn uses_synonymous_selector(&self) -> bool {
        self.0
            .protein
            .as_ref()
            .is_some_and(ProteinQuery::is_synonymous)
    }
    /// Check an allele's gene identity and explicit synonymous protein notation.
    pub fn matches_synonymous_protein(&self, gene: &GeneSymbol, notation: &str) -> bool {
        self.0.gene.as_ref() == Some(gene)
            && self.0.protein.as_ref().is_some_and(|protein| {
                protein.is_synonymous() && protein.forms().iter().any(|form| form == notation)
            })
    }
    /// Whether to list and summarize native ClinVar variation records by gene.
    pub fn clinvar_gene_listing(&self) -> bool {
        self.0.source == Some(VariantSearchSource::Clinvar)
    }
    /// Compare a source protein spelling with the caller's checked substitution spellings.
    pub fn matches_protein(&self, gene: Option<&str>, notation: &str) -> bool {
        self.0
            .gene
            .as_ref()
            .is_some_and(|g| Some(g.as_str()) == gene)
            && self
                .0
                .protein
                .as_ref()
                .is_some_and(|p| p.snpeff_forms().any(|form| form == notation))
    }
    /// Exact source query, using checked protein spellings for SnpEff substitutions.
    pub fn source_query(&self) -> String {
        if self.clinvar_gene_listing()
            && let Some(gene) = &self.0.gene
        {
            return self.0.clinvar_query(gene);
        }
        if let Some(q) = &self.0.query {
            return q.to_string();
        }
        if let (Some(gene), Some(coding)) = (&self.0.gene, &self.0.coding) {
            return format!("{gene}[GENE] AND \"{coding}\"[VRNM]");
        }
        if let (Some(gene), Some(protein)) = (&self.0.gene, &self.0.protein)
            && protein.is_synonymous()
        {
            return format!("{gene}[GENE] AND \"{protein}\"[VRNM]");
        }
        let mut term = match (&self.0.region, &self.0.gene, &self.0.protein) {
            (Some(region), _, _) => region.to_string(),
            (_, Some(gene), Some(protein)) => {
                let forms = protein
                    .snpeff_forms()
                    .map(|p| format!("\"{}\"", literal(&p)))
                    .collect::<Vec<_>>()
                    .join(" OR ");
                format!(
                    "snpeff.ann.genename:{} AND snpeff.ann.hgvs_p:({forms})",
                    literal(gene.as_str())
                )
            }
            _ => String::new(),
        };
        self.0.append_filters(&mut term);
        term
    }
    /// Assembly explicitly declared in the request.
    pub fn build(&self) -> Option<Build> {
        self.0.build
    }
    /// Assembly sent to the MyVariant index.
    pub fn myvariant_build(&self) -> Build {
        self.build().unwrap_or(super::VariantGet::DEFAULT_BUILD)
    }
    /// Echo the chosen assembly and carry it through MyVariant pagination.
    pub fn with_myvariant_build(mut self) -> Self {
        if !self.uses_clinvar_selector() {
            self.0.build = Some(self.myvariant_build());
        }
        self
    }
    /// Native page size, clipped at this command's result-window boundary.
    pub fn limit(&self) -> u32 {
        self.0.limit.min(Self::MAX_RESULTS - self.0.offset)
    }
    /// Native page offset.
    pub fn offset(&self) -> u32 {
        self.0.offset
    }
}
impl crate::Paged for VariantSearch {
    type Offset = u32;
    fn set_page_offset(&mut self, offset: Self::Offset) {
        self.0.offset = offset;
    }
}

impl Fields {
    fn validate_clinvar(&self) -> Result<(), QueryInvalid> {
        if self.gene.is_none()
            || self.protein.is_some()
            || self.coding.is_some()
            || self.region.is_some()
            || self.query.is_some()
            || self.build.is_some()
            || self.condition.is_some()
            || self.has.is_some()
        {
            return Err(QueryInvalid::new(&[
                "source",
                "gene",
                "protein",
                "coding",
                "region",
                "query",
                "build",
                "condition",
                "has",
            ]));
        }
        for (field, value) in [
            ("classification", &self.classification),
            ("review_status", &self.review_status),
        ] {
            if value.as_ref().is_some_and(|v| {
                let text = v.as_str();
                text.chars().count() > MAX_FILTER_CHARS
                    || text.chars().any(char::is_control)
                    || text.contains(['"', '\\', '[', ']'])
            }) {
                return Err(QueryInvalid::new(&[field]));
            }
        }
        Ok(())
    }

    fn clinvar_query(&self, gene: &GeneSymbol) -> String {
        let mut term = format!("{gene}[GENE]");
        if let Some(classification) = &self.classification {
            let property = classification.as_str().to_ascii_lowercase();
            let property = match property.as_str() {
                "uncertain significance" => "vus",
                "conflicting classifications of pathogenicity" => "has conflicts",
                other => other,
            };
            term.push_str(&format!(" AND \"clinsig {property}\"[prop]"));
        }
        if let Some(status) = &self.review_status {
            term.push_str(&format!(" AND \"{status}\"[rvst]"));
        }
        term
    }

    fn resolve_shorthand(&mut self) {
        if self.source.is_none()
            && self.gene.is_none()
            && self.protein.is_none()
            && self.coding.is_none()
            && self.region.is_none()
            && let Some((gene, protein)) = self.query.as_ref().and_then(|q| parse_shorthand(&q.0))
        {
            self.gene = Some(gene);
            self.protein = Some(protein);
            self.query = None;
        }
    }
    fn filtered(&self) -> bool {
        self.review_status.is_some() || self.condition.is_some() || self.has.is_some()
    }
    fn append_filters(&self, term: &mut String) {
        for (field, value) in [
            ("review_status", &self.review_status),
            ("conditions.name", &self.condition),
        ] {
            if let Some(value) = value {
                term.push_str(&format!(
                    " AND clinvar.rcv.{field}:\"{}\"",
                    literal(value.as_str())
                ));
            }
        }
        if let Some(VariantSearchField::Clinvar) = self.has {
            term.push_str(" AND _exists_:clinvar.variant_id");
        }
    }
}

// MyVariant query documentation, "Escaping reserved characters":
// https://docs.myvariant.info/en/latest/doc/variant_query_service.html#escaping-reserved-characters
// This changes source syntax only; it never rewrites the declared symbol or substitution.
fn literal(value: &str) -> String {
    let mut escaped = String::new();
    for c in value.chars() {
        if "+-=|&><!(){}[]^\"~*?:\\/".contains(c) {
            escaped.push('\\');
        }
        escaped.push(c);
    }
    escaped
}
