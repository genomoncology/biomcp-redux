//! Native registry advanced expressions.
use biomcp_types::TrialSearch;
use std::collections::BTreeMap;

/// Every search row asks for these; a date's type is its actual or estimated qualifier.
const FIELDS: &str = concat!(
    "NCTId,BriefTitle,OverallStatus,Phase,Condition,InterventionName,LastUpdatePostDate,HasResults",
    ",LeadSponsorName,StartDate,StartDateType,PrimaryCompletionDate,PrimaryCompletionDateType",
    ",WhyStopped,Acronym,OfficialTitle"
);

/// Text fields where a trial can name a gene, beside the places of its sites: those of the
/// registry's general search, then criteria, publications and posted results. No trial that
/// writes the gene outside its places was lost with these for 27 genes (1715).
/// <https://clinicaltrials.gov/api/v2/studies/search-areas>
const NAMING: [&str; 16] = [
    "ConditionSearch",
    "InterventionSearch",
    "OutcomeSearch",
    "IdSearch",
    "SponsorSearch",
    "ResponsiblePartySearch",
    "ContactSearch",
    "BriefSummary",
    "DetailedDescription",
    "EligibilitySearch",
    "BioSpecDescription",
    "ReferenceCitation",
    "SeeAlsoLinkLabel",
    "BaselineMeasureTitle",
    "BaselineClassTitle",
    "OutcomeClassTitle",
];

pub(super) fn base_parameters(query: &TrialSearch) -> BTreeMap<String, String> {
    let mut fields = FIELDS.to_owned();
    if query.arms_for().is_some() {
        fields.push_str(concat!(
            ",ArmGroupLabel,ArmGroupType,ArmGroupDescription,ArmGroupInterventionName",
            ",InterventionArmGroupLabel,InterventionOtherName,DesignPrimaryPurpose"
        ));
    }
    if !query.country().is_empty() {
        fields.push_str(",LocationCountry");
    }
    if query.gene().is_some() && !query.count_only() {
        fields.push_str(",EligibilityCriteria,BriefSummary,DetailedDescription,Keyword");
    }
    BTreeMap::from([
        ("countTotal".into(), "true".into()),
        (
            "pageSize".into(),
            if query.count_only() {
                "1".into()
            } else {
                query.limit().to_string()
            },
        ),
        ("fields".into(), fields),
    ])
}

pub(super) fn advanced(
    query: &TrialSearch,
    gene: Option<&str>,
    broader_names: bool,
    id: Option<biodata::NctId>,
    sponsor: Option<&str>,
) -> String {
    let mut advanced: Vec<_> = gene
        .filter(|_| query.current_form())
        .map(|gene| format!("AREA[BasicSearch]({gene})"))
        .into_iter()
        .collect();
    advanced.extend(held_genes(query, gene).into_iter().map(named));
    if query.exact_condition() {
        advanced.push(format!(
            "({})",
            query
                .condition()
                .iter()
                .map(|condition| format!(
                    "(AREA[Condition]EXPANSION[None]{})",
                    quote(condition.as_str())
                ))
                .collect::<Vec<_>>()
                .join(" OR ")
        ));
    }
    if let Some(id) = id {
        advanced.push(format!("AREA[NCTId]{id}"));
    }
    if !query.country().is_empty() {
        advanced.push(format!(
            "({})",
            query
                .country()
                .iter()
                .map(|country| format!("AREA[LocationCountry]{}", quote(country)))
                .collect::<Vec<_>>()
                .join(" OR ")
        ));
    }
    if let Some(phase) = query.phase() {
        advanced.extend(
            phase
                .phases()
                .iter()
                .map(|phase| format!("AREA[Phase]{}", phase.as_str())),
        );
    }
    for (field, value) in [
        ("Acronym", query.acronym()),
        ("OfficialTitle", query.official_title()),
        ("EligibilityCriteria", query.criteria()),
        (
            "LocationFacility",
            query.facility().filter(|_| !broader_names),
        ),
    ] {
        if let Some(value) = value {
            // A group of quoted spellings BioMCP wrote is already registry syntax.
            if field == "EligibilityCriteria" && biomcp_types::is_criteria_group(value.as_str()) {
                advanced.push(format!("AREA[{field}]{value}"));
            } else {
                advanced.push(format!("AREA[{field}]{}", quote(value.as_str())));
            }
        }
    }
    if let Some(sponsor) = sponsor.filter(|_| !broader_names) {
        advanced.push(format!("AREA[{}]{}", sponsor_area(query), quote(sponsor)));
    }
    if let Some(study_type) = query.study_type() {
        advanced.push(format!("AREA[StudyType]{}", study_type.as_str()));
    }
    if let Some(age) = query.age() {
        advanced.push(format!(
            "(AREA[MinimumAge]RANGE[MIN,{age} years] OR AREA[MinimumAge]MISSING) AND \
            (AREA[MaximumAge]RANGE[{age} years,MAX] OR AREA[MaximumAge]MISSING)"
        ));
    }
    advanced.extend(updated_range(query));
    if query.has_results() {
        advanced.push("AREA[ResultsFirstPostDate]RANGE[MIN,MAX]".into());
    }
    advanced.extend(why_stopped(query));
    advanced.join(" AND ")
}

/// The searched genes: the one asked for, and the one a variant such as "KRAS G12C" opens with.
/// None on a page of a search from before they were held to what a trial says.
pub(super) fn held_genes<'a>(query: &'a TrialSearch, gene: Option<&'a str>) -> Vec<&'a str> {
    if !query.current_form() {
        return Vec::new();
    }
    let of_variant = query
        .variant()
        .and_then(|terms| biomcp_types::variant_gene(terms.as_str()))
        .filter(|symbol| !gene.is_some_and(|gene| gene.eq_ignore_ascii_case(symbol)));
    gene.into_iter().chain(of_variant).collect()
}

/// A gene held to what a trial says: the registry's general search also covers places, and reads
/// KRAS as the city of Graz. As a filter of its own, no text beside it can change what it binds to.
fn named(symbol: &str) -> String {
    let fields: String = NAMING
        .iter()
        .map(|field| format!(" OR AREA[{field}]({symbol})"))
        .collect();
    format!("(NOT AREA[LocationSearch]({symbol}){fields})")
}

fn updated_range(query: &TrialSearch) -> Option<String> {
    let since = query.updated_since();
    let until = query.updated_until();
    (since.is_some() || until.is_some()).then(|| {
        format!(
            "AREA[LastUpdatePostDate]RANGE[{},{}]",
            since.map_or("MIN".into(), ToString::to_string),
            until.map_or("MAX".into(), ToString::to_string)
        )
    })
}

/// Each stop reason word quoted, so registry operators in the caller's text stay plain words.
fn why_stopped(query: &TrialSearch) -> Option<String> {
    let words: Vec<_> = query.why_stopped_words().into_iter().map(quote).collect();
    (!words.is_empty()).then(|| format!("AREA[WhyStopped]({})", words.join(" AND ")))
}

pub(super) fn name_parameters(
    query: &TrialSearch,
    broader_names: bool,
    params: &mut BTreeMap<String, String>,
) {
    if let Some(value) = query.registry_page_token() {
        params.insert("pageToken".into(), value.into());
    }
    if broader_names {
        for (name, value) in [
            ("query.spons", query.sponsor()),
            ("query.locn", query.facility()),
        ] {
            if let Some(value) = value {
                params.insert(name.into(), value.to_string());
            }
        }
    }
}
/// SponsorSearch is the lead-or-collaborator area that query.spons searches.
fn sponsor_area(query: &TrialSearch) -> &'static str {
    if query.sponsor_role() == Some(&biomcp_types::SponsorRole::Any) {
        "SponsorSearch"
    } else {
        "LeadSponsorName"
    }
}
fn quote(value: &str) -> String {
    format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
}

/// Exact expression sent to the registry's general text search, when used.
pub(super) fn search_term(query: &TrialSearch, gene: Option<&str>) -> Option<String> {
    let mut text = Vec::new();
    if let Some(value) = query.query() {
        text.push(value.as_str().to_owned());
    }
    if let Some(value) = query.variant() {
        text.push(value.as_str().to_owned());
    }
    if let Some(value) = gene {
        text.push(value.to_owned());
    }
    if !query.keyword().is_empty() {
        let keywords = if text.is_empty() {
            super::alternatives(query.keyword())
        } else {
            for value in &mut text {
                *value = format!("({value})");
            }
            format!("({})", super::alternatives(query.keyword()))
        };
        text.push(keywords);
    } else if text.len() > 1 && query.current_form() {
        for value in text.iter_mut().filter(|value| open_operator(value)) {
            *value = format!("({value})");
        }
    }
    (!text.is_empty()).then(|| text.join(" AND "))
}

/// Whether an OR, AND or NOT stands outside the quotes and brackets of a text, so that text joined
/// to it would bind to one side alone. The registry reads these only in capitals. It refuses a
/// text with an open quote or bracket, which brackets around it could turn into another search.
fn open_operator(text: &str) -> bool {
    let (mut depth, mut quoted, mut escaped) = (0_u32, false, false);
    let mut outside = String::new();
    for c in text.chars() {
        if std::mem::take(&mut escaped) {
            continue;
        }
        match c {
            '\\' => escaped = true,
            '"' => quoted = !quoted,
            _ if quoted => {}
            '(' | '[' => depth += 1,
            ')' | ']' => match depth.checked_sub(1) {
                Some(outer) => depth = outer,
                None => return false,
            },
            _ if depth == 0 => {
                outside.push(c);
                continue;
            }
            _ => {}
        }
        outside.push(' ');
    }
    depth == 0
        && !quoted
        && biomcp_types::alphanumeric_words(&outside)
            .any(|word| matches!(word, "OR" | "AND" | "NOT"))
}
