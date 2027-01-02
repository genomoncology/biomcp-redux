use super::DrugSource;
use crate::QueryInvalid;
use crate::query::page_limit::PageLimit;
use biodata::Text;
use serde::{Deserialize, Serialize};

/// Drugs@FDA application order; omitted keeps the source's own order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(with = "str", extend("enum" = ["newest", "original-approval"])))]
pub enum DrugFdaSort {
    /// Latest submission status date first, ties by application number; applications with no
    /// dated submission last.
    Newest,
    /// Original approval date first, ties by application number; applications with no approved
    /// original submission last. BioMCP reads the whole match set and orders it.
    OriginalApproval,
}
/// An FDA application type, read from the prefix of openFDA's application_number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(with = "str", extend("enum" = ["nda", "anda", "bla"])))]
pub enum LabelApplicationType {
    /// New Drug Application.
    Nda,
    /// Abbreviated New Drug Application, the generics.
    Anda,
    /// Biologics License Application.
    Bla,
}
impl LabelApplicationType {
    /// The application_number prefix openFDA prints for this type.
    pub fn prefix(self) -> &'static str {
        match self {
            Self::Nda => "NDA",
            Self::Anda => "ANDA",
            Self::Bla => "BLA",
        }
    }
}
biodata::wire_enum! {
    /// Whether openFDA stated an application type for a label kept by an application-type filter.
    LabelApplicationTypeStatus {
        /// openFDA omitted application numbers on this label, so BioMCP kept it without inferring its type.
        NotStated => "not-stated"
    }
}
#[doc = " Search one drug source. Recalls take a name or firm, classification, \
    status, reason and initiation dates; counts are recall records. \
    WHO PQ takes a name, area or date range. Labels take indication or mechanism wording. \
    EMA takes a name, or indication and disease area wording. \
    Drugs@FDA takes a name, applicant or approval dates. CRLs take a name, company or application number. \
    FDA signals take a drug or report text. Withdrawals take a drug, indication or date. \
    Purple Book takes a name or BLA. NCI Thesaurus takes a name or target."]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "SearchFields")]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(with = "SearchFields"))]
pub struct DrugSearch(SearchFields);
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
struct SearchFields {
    /// Name or text. FDA signals search reports, withdrawals search indications or dates (YYYY[-MM[-DD]]).
    /// Optional for safety communications or with recall, WHO, label, applicant or approval filters.
    /// Labels and Drugs@FDA try exact names, then words.
    /// Label search covers the whole label and cannot be limited to the boxed warning.
    /// Safety communications match titles, linked names and text.
    #[cfg_attr(feature = "schema", schemars(extend("x-positional" = 0)))]
    #[serde(
        default,
        deserialize_with = "present_query",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "Text"))]
    query: Option<Text>,
    /// Use typed text only (no drug-name widening).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    exact_term: bool,
    /// First-page name token. Keep filters unchanged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    name_snapshot: Option<Text>,
    /// Exact openFDA Indications and Usage or EMA indication and disease area text. No synonyms.
    #[serde(
        default,
        deserialize_with = "present_query",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "Text"))]
    #[cfg_attr(feature = "schema", schemars(extend("x-required-component" = [crate::Source::OpenfdaLabel, crate::Source::Ema])))]
    indication: Option<Text>,
    /// Drugs NCI ties to a gene, protein or mutation.
    #[serde(
        default,
        deserialize_with = "present_query",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "Text"))]
    #[cfg_attr(feature = "schema", schemars(extend("x-required-component" = crate::Source::Ncit)))]
    target: Option<Text>,
    /// Page token.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-required-component" = crate::Source::Ncit)))]
    next_page: Option<Text>,
    /// Match exact wording, no synonyms or class inference.
    /// "Janus kinase" misses Jakafi ("Janus Associated Kinases").
    #[serde(
        default,
        deserialize_with = "present_query",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "Text"))]
    #[cfg_attr(feature = "schema", schemars(extend("x-required-component" = crate::Source::OpenfdaLabel)))]
    mechanism_of_action: Option<Text>,
    /// Application type.
    /// openFDA labels without a number follow, marked not-stated.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    #[cfg_attr(feature = "schema", schemars(extend("x-comma-separated" = true)))]
    #[cfg_attr(feature = "schema", schemars(extend("x-required-component" = [crate::Source::OpenfdaLabel, crate::Source::Drugsfda])))]
    application_type: Box<[LabelApplicationType]>,
    /// Sponsor name prefix, any case.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-required-component" = crate::Source::Drugsfda)))]
    applicant: Option<Text>,
    /// CRL sponsor company phrase.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-required-component" = crate::Source::FdaCrl)))]
    company: Option<Text>,
    /// Newest (latest submission, incl. supplements) or original-approval; undated last. Default: FDA order.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-required-component" = crate::Source::Drugsfda)))]
    sort: Option<DrugFdaSort>,
    /// First approved in or after (YYYY[-MM[-DD]]). Alone, lists all in range, newest first.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-required-component" = crate::Source::Drugsfda)))]
    approved_from: Option<biodata::PartialDate>,
    /// First approved in or before (YYYY[-MM[-DD]]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-required-component" = crate::Source::Drugsfda)))]
    approved_to: Option<biodata::PartialDate>,
    /// FDA novel drugs only: NDAs and BLAs of Type 1 or Type 1/4.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[cfg_attr(feature = "schema", schemars(extend("x-required-component" = crate::Source::Drugsfda)))]
    novel_drugs: bool,
    /// Exact phrase in recall firm name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-required-component" = crate::Source::FdaDrugRecall)))]
    firm: Option<Text>,
    /// FDA recall classification.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-required-component" = crate::Source::FdaDrugRecall)))]
    classification: Option<super::DrugRecallClassification>,
    /// Literal recall status.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-required-component" = crate::Source::FdaDrugRecall)))]
    status: Option<Text>,
    /// Recall reason phrase.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-required-component" = crate::Source::FdaDrugRecall)))]
    reason: Option<Text>,
    /// Initiated on or after (YYYY-MM-DD).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-required-component" = crate::Source::FdaDrugRecall)))]
    initiated_from: Option<biodata::PartialDate>,
    /// Initiated on or before (YYYY-MM-DD).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-required-component" = crate::Source::FdaDrugRecall)))]
    initiated_to: Option<biodata::PartialDate>,

    /// Prequalified in or after (YYYY[-MM[-DD]]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-required-component" = crate::Source::WhoPq)))]
    prequalified_from: Option<biodata::PartialDate>,
    /// Prequalified in or before (YYYY[-MM[-DD]]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-required-component" = crate::Source::WhoPq)))]
    prequalified_to: Option<biodata::PartialDate>,
    /// Therapeutic area, whole words, any case.
    #[serde(
        default,
        deserialize_with = "present_query",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "Text"))]
    #[cfg_attr(feature = "schema", schemars(extend("x-required-component" = crate::Source::WhoPq)))]
    therapeutic_area: Option<Text>,

    /// Presentation rows, as do --strength and --device.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[cfg_attr(feature = "schema", schemars(extend("x-required-component" = crate::Source::PurpleBook)))]
    presentations: bool,
    /// Presentation strength, any case or spacing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-required-component" = crate::Source::PurpleBook)))]
    strength: Option<Text>,
    /// Presentation device, any case.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-required-component" = crate::Source::PurpleBook)))]
    device: Option<Text>,
    /// Drug source. Empty name searches may retry other sources' names.
    #[serde(default)]
    #[cfg_attr(feature = "schema", schemars(with = "DrugSource", extend("default" = "mychem")))]
    source: SearchSource,
    /// ChEMBL name field. Default: preferred.
    #[serde(
        default,
        deserialize_with = "selected_name",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "super::DrugNameSelector"))]
    #[cfg_attr(feature = "schema", schemars(extend("x-required-component" = crate::Source::Chembl)))]
    name_selector: Option<super::DrugNameSelector>,
    /// Rows per page (Purple Book summaries: all).
    #[serde(default)]
    #[cfg_attr(feature = "schema", schemars(with = "u32", range(min = 1, max = 50), extend("default" = 10)))]
    limit: PageLimit,
    /// Rows to skip (Purple Book: presentation rows only).
    #[serde(default)]
    offset: u32,
}
crate::query::validation::checked_query!(DrugSearch, SearchFields);
impl TryFrom<SearchFields> for DrugSearch {
    type Error = QueryInvalid;
    fn try_from(mut fields: SearchFields) -> Result<Self, Self::Error> {
        if fields.target.is_some() {
            // Only the Thesaurus takes a target.
            fields.source.0.get_or_insert(DrugSource::Ncit);
        }
        let source = fields.source.effective();
        validate_target(&fields, source)?;
        validate_source_filters(&fields, source)?;
        validate_purple_book_selection(&fields, source)?;
        validate_approved(&fields, source)?;
        let who_filters = validate_who(&fields, source)?;
        super::recall::validate_search(
            source,
            fields.query.is_some()
                || fields.indication.is_some()
                || fields.mechanism_of_action.is_some()
                || fields.applicant.is_some()
                || fields.company.is_some()
                || fields.target.is_some()
                || (source == DrugSource::WhoPq && who_filters)
                // validate_approved keeps the approval window to Drugs@FDA.
                || fields.approved_from.is_some()
                || fields.approved_to.is_some()
                // FDA's safety communications and CRLs list newest first with no name.
                || matches!(
                    source,
                    DrugSource::FdaDsc | DrugSource::FdaWithdrawnApprovals | DrugSource::FdaCrl
                ),
            fields.firm.is_some()
                || fields.classification.is_some()
                || fields.status.is_some()
                || fields.reason.is_some()
                || fields.initiated_from.is_some()
                || fields.initiated_to.is_some(),
            fields.initiated_from,
            fields.initiated_to,
        )?;
        let query = Self(fields);
        validate_names(&query)?;
        Ok(query)
    }
}
/// A target's drugs come in pages cut by size, so a bare offset doesn't fit them.
fn validate_target(fields: &SearchFields, source: DrugSource) -> Result<(), QueryInvalid> {
    if source == DrugSource::Ncit && fields.query.is_none() && fields.target.is_none() {
        return Err(QueryInvalid::new(&["query", "target"]));
    }
    if fields.target.is_none() {
        return match fields.next_page {
            Some(_) => Err(QueryInvalid::new(&["next_page", "target"])),
            None => Ok(()),
        };
    }
    let other = [
        (source != DrugSource::Ncit, "source"),
        (fields.query.is_some(), "query"),
        (fields.exact_term, "exact_term"),
        (fields.offset > 0, "offset"),
    ]
    .into_iter()
    .find_map(|(given, name)| given.then_some(name));
    other.map_or(Ok(()), |name| Err(QueryInvalid::new(&[name, "target"])))
}
fn validate_source_filters(fields: &SearchFields, source: DrugSource) -> Result<(), QueryInvalid> {
    if !(1..=50).contains(&fields.limit.effective()) {
        return Err(QueryInvalid::new(&["limit"]));
    }
    if fields.indication.is_some() && !matches!(source, DrugSource::OpenfdaLabel | DrugSource::Ema)
    {
        return Err(QueryInvalid::new(&["indication", "source"]));
    }
    if fields.mechanism_of_action.is_some() && source != DrugSource::OpenfdaLabel {
        return Err(QueryInvalid::new(&["mechanism_of_action", "source"]));
    }
    if !fields.application_type.is_empty()
        && !matches!(source, DrugSource::OpenfdaLabel | DrugSource::Drugsfda)
    {
        return Err(QueryInvalid::new(&["application_type", "source"]));
    }
    if fields.name_selector.is_some() && source != DrugSource::Chembl {
        return Err(QueryInvalid::new(&["name_selector", "source"]));
    }
    if fields.applicant.is_some() && source != DrugSource::Drugsfda {
        return Err(QueryInvalid::new(&["applicant", "source"]));
    }
    if fields.company.is_some() && source != DrugSource::FdaCrl {
        return Err(QueryInvalid::new(&["company", "source"]));
    }
    if fields.sort.is_some() && source != DrugSource::Drugsfda {
        return Err(QueryInvalid::new(&["sort", "source"]));
    }
    if fields.novel_drugs && source != DrugSource::Drugsfda {
        return Err(QueryInvalid::new(&["novel_drugs", "source"]));
    }
    Ok(())
}
fn validate_who(fields: &SearchFields, source: DrugSource) -> Result<bool, QueryInvalid> {
    let who_dates = fields.prequalified_from.is_some() || fields.prequalified_to.is_some();
    if who_dates && source != DrugSource::WhoPq {
        return Err(QueryInvalid::new(&[
            "prequalified_from",
            "prequalified_to",
            "source",
        ]));
    }
    if fields.therapeutic_area.is_some() && source != DrugSource::WhoPq {
        return Err(QueryInvalid::new(&["therapeutic_area", "source"]));
    }
    let who_filters = who_dates || fields.therapeutic_area.is_some();
    if source == DrugSource::WhoPq && fields.query.is_none() && !who_filters {
        return Err(QueryInvalid::new(&[
            "query",
            "therapeutic_area",
            "prequalified_from",
            "prequalified_to",
        ])
        .with_message(crate::ErrorMessage::WhoSearchFilters));
    }
    if fields
        .prequalified_from
        .zip(fields.prequalified_to)
        .is_some_and(|(a, b)| {
            (a.year(), a.month().unwrap_or(1), a.day().unwrap_or(1))
                > (b.year(), b.month().unwrap_or(12), b.day().unwrap_or(31))
        })
    {
        return Err(QueryInvalid::new(&["prequalified_from", "prequalified_to"]));
    }
    Ok(who_filters)
}
impl DrugSearch {
    /// Retry a source-stated name while preserving every native filter and page selector.
    pub fn with_name(&self, name: Text) -> Self {
        let mut query = self.clone();
        query.0.query = Some(name);
        query
    }
    /// The same search for another target, from the first page.
    pub fn with_target(&self, target: Text) -> Self {
        let mut query = self.clone();
        query.0.target = Some(target);
        query.0.next_page = None;
        query.0.offset = 0;
        query
    }
    /// Search a remaining alias on its own, without the original name group's continuation.
    pub fn with_exact_name(&self, name: Text) -> Self {
        let mut query = self.with_name(name);
        query.0.exact_term = true;
        query.0.name_snapshot = None;
        query
    }
    /// Switch a drug name search to an indication search on the same source, from the first page.
    pub fn as_indication(&self, indication: Text) -> Result<Self, QueryInvalid> {
        let mut fields = self.0.clone();
        fields.query = None;
        fields.indication = Some(indication);
        fields.exact_term = false;
        fields.name_snapshot = None;
        fields.offset = 0;
        fields.try_into()
    }
    /// Select the native ChEMBL synonym filter without changing the request's other fields.
    pub fn with_name_selector(
        &self,
        selector: super::DrugNameSelector,
    ) -> Result<Self, QueryInvalid> {
        let mut fields = self.0.clone();
        fields.name_selector = Some(selector);
        fields.try_into()
    }
    /// Whether the caller chose a literal ChEMBL name filter.
    pub fn explicit_name_selector(&self) -> bool {
        self.0.name_selector.is_some()
    }
    /// Inclusive WHO prequalification lower bound.
    pub fn prequalified_from(&self) -> Option<biodata::PartialDate> {
        self.0.prequalified_from
    }
    /// Inclusive WHO prequalification upper bound.
    pub fn prequalified_to(&self) -> Option<biodata::PartialDate> {
        self.0.prequalified_to
    }
    /// Words of WHO's own Therapeutic Area column.
    pub fn therapeutic_area(&self) -> Option<&Text> {
        self.0.therapeutic_area.as_ref()
    }
    /// Construct a literal name search through the same checked fields as every input surface.
    pub fn named(query: Text, source: DrugSource, limit: u32) -> Result<Self, QueryInvalid> {
        SearchFields {
            query: Some(query),
            exact_term: false,
            name_snapshot: None,
            indication: None,
            mechanism_of_action: None,
            target: None,
            next_page: None,
            application_type: Box::default(),
            source: SearchSource(Some(source)),
            limit: PageLimit::of(limit),
            offset: 0,
            applicant: None,
            company: None,
            sort: None,
            approved_from: None,
            approved_to: None,
            novel_drugs: false,
            firm: None,
            classification: None,
            status: None,
            reason: None,
            initiated_from: None,
            initiated_to: None,
            prequalified_from: None,
            prequalified_to: None,
            therapeutic_area: None,
            presentations: false,
            strength: None,
            device: None,
            name_selector: None,
        }
        .try_into()
    }
    /// Checked native selector, with preferred name as the ChEMBL default.
    pub fn name_selector(&self) -> super::DrugNameSelector {
        self.0
            .name_selector
            .unwrap_or(super::DrugNameSelector::Preferred)
    }
}
fn validate_purple_book_selection(
    fields: &SearchFields,
    source: DrugSource,
) -> Result<(), QueryInvalid> {
    if (fields.presentations || fields.strength.is_some() || fields.device.is_some())
        && source != DrugSource::PurpleBook
    {
        return Err(QueryInvalid::new(&[
            "presentations",
            "strength",
            "device",
            "source",
        ]));
    }
    Ok(())
}
/// The original approval window: Drugs@FDA only, and never ending before it starts.
fn validate_approved(fields: &SearchFields, source: DrugSource) -> Result<(), QueryInvalid> {
    let window = fields.approved_from.is_some() || fields.approved_to.is_some();
    if window && source != DrugSource::Drugsfda {
        return Err(QueryInvalid::new(&[
            "approved_from",
            "approved_to",
            "source",
        ]));
    }
    if fields
        .approved_from
        .zip(fields.approved_to)
        .is_some_and(|(a, b)| {
            (a.year(), a.month().unwrap_or(1), a.day().unwrap_or(1))
                > (b.year(), b.month().unwrap_or(12), b.day().unwrap_or(31))
        })
    {
        return Err(QueryInvalid::new(&["approved_from", "approved_to"]));
    }
    Ok(())
}
fn present_query<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<Text>, D::Error> {
    Text::deserialize(d).map(Some)
}

// The command needs to know whether the caller supplied a source. Public JSON names the effective source.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct SearchSource(Option<DrugSource>);

impl SearchSource {
    fn effective(self) -> DrugSource {
        self.0.unwrap_or(DrugSource::Mychem)
    }
}

impl Serialize for SearchSource {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.effective().serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for SearchSource {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        DrugSource::deserialize(d).map(|source| Self(Some(source)))
    }
}

fn selected_name<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<super::DrugNameSelector>, D::Error> {
    super::DrugNameSelector::deserialize(d).map(Some)
}
impl DrugSearch {
    /// Whether the Purple Book search returns presentation rows.
    pub fn purple_book_presentations(&self) -> bool {
        self.0.presentations || self.0.strength.is_some() || self.0.device.is_some()
    }
    /// Switch a Purple Book summary to the first page of its FDA presentation rows.
    pub fn purple_book_details(&self) -> Result<Self, QueryInvalid> {
        let mut fields = self.0.clone();
        fields.presentations = true;
        fields.offset = 0;
        fields.try_into()
    }
    /// Exact Purple Book strength cell.
    pub fn strength(&self) -> Option<&Text> {
        self.0.strength.as_ref()
    }
    /// Exact Purple Book device or other product presentation.
    pub fn device(&self) -> Option<&Text> {
        self.0.device.as_ref()
    }
    /// Literal source query, without rewriting.
    pub fn query(&self) -> Option<&Text> {
        self.0.query.as_ref()
    }
    /// Literal native Indications and Usage phrase; never an inferred indication.
    pub fn indication(&self) -> Option<&Text> {
        self.0.indication.as_ref()
    }
    /// `--indication` takes the wording of the selected source's indications; the indication
    /// alone says whether the source has the word.
    pub fn source_words(&self) -> Vec<crate::SourceWord<'_>> {
        let source = self.source();
        let indication = self.0.indication.as_ref();
        let check = || {
            let alone = indication
                .and_then(|word| Self::named(word.clone(), source, 1).ok())
                .and_then(|named| {
                    let mut fields = named.0;
                    fields.indication = fields.query.take();
                    Self::try_from(fields).ok()
                });
            let mut asked = self.0.clone();
            (asked.limit, asked.offset) = (PageLimit::of(1), 0);
            let already = alone.as_ref().is_some_and(|alone| alone.0 == asked);
            crate::WordCheck::alone(alone.map(crate::Request::SearchDrug), already)
        };
        crate::SourceWord::asked("indication", indication, source.source(), check)
            .into_iter()
            .collect()
    }
    /// Literal native Mechanism of Action phrase; never an inferred drug class.
    pub fn mechanism_of_action(&self) -> Option<&Text> {
        self.0.mechanism_of_action.as_ref()
    }
    /// List the drugs that the NCI Thesaurus ties to this target.
    pub fn against(target: Text) -> Result<Self, QueryInvalid> {
        let mut fields = Self::named(target.clone(), DrugSource::Ncit, 10)?.0;
        fields.limit = PageLimit::default();
        fields.query = None;
        fields.target = Some(target);
        fields.try_into()
    }
    /// The target whose drugs are listed.
    pub fn target(&self) -> Option<&Text> {
        self.0.target.as_ref()
    }
    /// The row and list that a later page of a target's drugs opens.
    pub fn next_page(&self) -> Option<&Text> {
        self.0.next_page.as_ref()
    }
    /// The same list from the page that this token opens, or from the start.
    pub fn at_token(&self, token: Option<Text>) -> Self {
        let mut query = self.clone();
        query.0.next_page = token;
        query
    }
    /// Application types to keep in openFDA labels or Drugs@FDA; empty keeps every type.
    pub fn application_type(&self) -> &[LabelApplicationType] {
        &self.0.application_type
    }
    /// Start of a Drugs@FDA sponsor name, matched by the source without letter case.
    pub fn applicant(&self) -> Option<&Text> {
        self.0.applicant.as_ref()
    }
    /// Exact phrase in the published openFDA CRL company name.
    pub fn company(&self) -> Option<&Text> {
        self.0.company.as_ref()
    }
    /// Construct a company-filtered CRL search through the same checked fields as every input surface.
    pub fn with_company(
        company: Text,
        source: DrugSource,
        limit: u32,
    ) -> Result<Self, QueryInvalid> {
        SearchFields {
            query: None,
            exact_term: false,
            name_snapshot: None,
            indication: None,
            mechanism_of_action: None,
            target: None,
            next_page: None,
            application_type: Box::default(),
            source: SearchSource(Some(source)),
            limit: PageLimit::of(limit),
            offset: 0,
            applicant: None,
            company: Some(company),
            sort: None,
            approved_from: None,
            approved_to: None,
            novel_drugs: false,
            firm: None,
            classification: None,
            status: None,
            reason: None,
            initiated_from: None,
            initiated_to: None,
            prequalified_from: None,
            prequalified_to: None,
            therapeutic_area: None,
            presentations: false,
            strength: None,
            device: None,
            name_selector: None,
        }
        .try_into()
    }
    /// Requested Drugs@FDA application order; none keeps the source order.
    pub fn sort(&self) -> Option<DrugFdaSort> {
        self.0.sort
    }
    /// Inclusive lower bound on a Drugs@FDA application's original approval date.
    pub fn approved_from(&self) -> Option<biodata::PartialDate> {
        self.0.approved_from
    }
    /// Inclusive upper bound on a Drugs@FDA application's original approval date.
    pub fn approved_to(&self) -> Option<biodata::PartialDate> {
        self.0.approved_to
    }
    /// Keep only FDA novel drugs: original NDA and BLA approvals classed Type 1 or Type 1/4.
    pub fn novel_drugs(&self) -> bool {
        self.0.novel_drugs
    }
    /// Selected native recall filter.
    pub fn firm(&self) -> Option<&Text> {
        self.0.firm.as_ref()
    }
    /// Selected native recall filter.
    pub fn classification(&self) -> Option<super::DrugRecallClassification> {
        self.0.classification
    }
    /// Selected native recall filter.
    pub fn status(&self) -> Option<&Text> {
        self.0.status.as_ref()
    }
    /// Selected native recall filter.
    pub fn reason(&self) -> Option<&Text> {
        self.0.reason.as_ref()
    }
    /// Selected native recall filter.
    pub fn initiated_from(&self) -> Option<biodata::PartialDate> {
        self.0.initiated_from
    }
    /// Selected native recall filter.
    pub fn initiated_to(&self) -> Option<biodata::PartialDate> {
        self.0.initiated_to
    }

    /// Single selected native source.
    pub fn source(&self) -> DrugSource {
        self.0.source.effective()
    }
    /// Default discovery promotes complete names; explicit sources retain native order.
    pub fn ranks_default_names(&self) -> bool {
        self.0.source.0.is_none()
    }
    /// Native page bound.
    pub fn limit(&self) -> u32 {
        self.0.limit.effective()
    }
    /// Most drugs a page of a target's drugs, when the caller said so.
    pub fn drug_list_limit(&self) -> Option<u32> {
        self.target().and_then(|_| self.0.limit.stated())
    }
    /// Native page offset.
    pub fn offset(&self) -> u32 {
        self.0.offset
    }
}
impl crate::Paged for DrugSearch {
    type Offset = u32;
    fn set_page_offset(&mut self, offset: Self::Offset) {
        self.0.offset = offset;
    }
    fn clear_page_context(&mut self) {
        self.0.name_snapshot = None;
    }
}

/// Sources that search a typed drug name together with the drug's other names by default.
const WIDENING: [DrugSource; 6] = [
    DrugSource::OpenfdaLabel,
    DrugSource::Drugsfda,
    DrugSource::FdaDrugRecall,
    DrugSource::FdaCrl,
    DrugSource::Ema,
    DrugSource::FdaDsc,
];

impl DrugSource {
    /// A retry on one of these sources must keep the alternate name literal,
    /// even when the original query took a shortcut before building a group.
    pub fn searches_name_groups(self) -> bool {
        WIDENING.contains(&self)
    }
}

fn widens(fields: &SearchFields) -> bool {
    let source = fields.source.effective();
    !fields.exact_term
        && source.searches_name_groups()
        && fields.query.as_ref().is_some_and(|name| {
            // A native record identifier names one record, never a drug with other names.
            if source == DrugSource::FdaCrl && super::parse_crl_application(name.as_str()).is_some()
            {
                return false;
            }
            match name.as_str().parse::<biodata::DrugId>() {
                Ok(id) => !DrugSource::Drugsfda.accepts(&id) && !source.accepts(&id),
                Err(_) => true,
            }
        })
}

fn validate_names(query: &DrugSearch) -> Result<(), QueryInvalid> {
    let fields = &query.0;
    if fields.name_snapshot.is_some() && !widens(fields) {
        return Err(QueryInvalid::new(&["exact_term", "name_snapshot"]));
    }
    Ok(())
}

impl DrugSearch {
    /// Whether the caller asked for the typed name only.
    pub fn exact_term(&self) -> bool {
        self.0.exact_term
    }
    /// Whether this search takes the typed name together with the drug's other names, as the
    /// widening sources do unless the caller asked for the typed name only.
    pub fn widens_drug_names(&self) -> bool {
        widens(&self.0)
    }
    /// Caller-authorized retained names and native discovery step.
    pub fn name_snapshot(&self) -> Option<&Text> {
        self.0.name_snapshot.as_ref()
    }
    /// Freeze the resolved names and discovery step in subsequent native pages.
    pub fn with_name_snapshot(&self, snapshot: Text) -> Self {
        let mut query = self.clone();
        query.0.name_snapshot = Some(snapshot);
        query
    }
}
