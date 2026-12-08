//! Native fields establishing complete label-name equality.
biodata::canonical_enum! {
    /// Complete native name fields matching the requested label name.
    DrugNameMatch, SourceUnknown {
        /// The complete brand name matches.
        Brand => "brand",
        /// The complete generic name matches.
        Generic => "generic",
        /// Both complete name fields match.
        Both => "both",
    }
}

impl DrugNameMatch {
    /// Whether a source-stated name is the same drug name as the input, ignoring case, spaces and
    /// hyphens. Use only on candidates the source returned: this confirms identity, never finds it.
    pub fn same_identity(value: &str, input: &str) -> bool {
        let key = |text: &str| {
            text.chars()
                .filter(|c| !c.is_whitespace() && *c != '-')
                .flat_map(char::to_lowercase)
                .collect::<String>()
        };
        key(value) == key(input)
    }
    /// Retain the source fields establishing equality.
    pub fn from_fields(brand: bool, generic: bool) -> Option<Self> {
        match (brand, generic) {
            (true, true) => Some(Self::Both),
            (true, false) => Some(Self::Brand),
            (false, true) => Some(Self::Generic),
            _ => None,
        }
    }
}

impl DrugNameMatch {
    /// The one list of trailing salt, ester and hydrate words (1420): a generic input matches a
    /// source name with one of them after it, and a search widens a salt form's name to its
    /// molecule by stripping them. This list does not imply chemical equivalence.
    pub const SALT_OR_ESTER_WORDS: [&'static str; 32] = [
        "acetate",
        "besilate",
        "besylate",
        "bisulfate",
        "bromide",
        "calcium",
        "chloride",
        "citrate",
        "dihydrate",
        "dihydrochloride",
        "ditosylate",
        "fumarate",
        "hemifumarate",
        "hyclate",
        "hydrobromide",
        "hydrochloride",
        "lactate",
        "magnesium",
        "malate",
        "maleate",
        "mesilate",
        "mesylate",
        "monohydrate",
        "phosphate",
        "potassium",
        "sodium",
        "succinate",
        "sulfate",
        "tartrate",
        "tosylate",
        "trihydrate",
        "tromethamine",
    ];
    /// Primary USAN nomenclature guidance for a single modifying salt or ester term.
    pub const NAMING_GUIDANCE: &'static str = "https://www.ama-assn.org/about/united-states-adopted-names-usan/united-states-adopted-names-naming-guidelines";
    /// Exact generic name or the input followed by one approved term, with no recursive stripping.
    pub fn generic_name(value: &str, input: &str) -> bool {
        Self::same_identity(value, input)
            || value.rsplit_once(' ').is_some_and(|(base, suffix)| {
                Self::same_identity(base, input)
                    && Self::SALT_OR_ESTER_WORDS
                        .iter()
                        .any(|word| Self::same_identity(suffix, word))
            })
    }
}
