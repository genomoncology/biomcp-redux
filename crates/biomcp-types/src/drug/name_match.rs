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
        Self::identity_key(value) == Self::identity_key(input)
    }
    /// The form `same_identity` compares: lower case, without spaces or hyphens. Two names are
    /// the same identity exactly when their keys are equal, so a caller comparing one name with
    /// many can key each once (1428).
    pub fn identity_key(text: &str) -> String {
        text.chars()
            .filter(|c| !c.is_whitespace() && *c != '-')
            .flat_map(char::to_lowercase)
            .collect()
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
    /// USAN's guidance on naming a drug's salts and esters.
    pub const NAMING_GUIDANCE: &'static str = "https://www.ama-assn.org/about/united-states-adopted-names-usan/united-states-adopted-names-naming-guidelines";
    /// Whether `long` is `short` with more words after it, so that it can name a form of it.
    pub fn extends(long: &str, short: &str) -> bool {
        let mut longer = long.split_whitespace();
        !short.trim().is_empty()
            && short.split_whitespace().all(|word| {
                longer
                    .next()
                    .is_some_and(|own| Self::same_identity(own.trim_end_matches(','), word))
            })
            && longer.next().is_some()
    }
}

/// Whether two names, a source's and the asked one, are one drug as the sources state it (1759).
pub type SameDrug<'a> = &'a dyn Fn(&str, &str) -> bool;

/// Strip a trailing FDA 4-letter lowercase biologic suffix (`-[a-z]{4}`), e.g.
/// `sacituzumab govitecan-hziy` -> `sacituzumab govitecan`.
pub fn biologic_suffix_base(name: &str) -> Option<&str> {
    let (base, suffix) = name.trim().rsplit_once('-')?;
    let valid_suffix = suffix.len() == 4 && suffix.bytes().all(|b| b.is_ascii_lowercase());
    let base = base.trim_end();
    (valid_suffix && base.len() >= 5 && !base.ends_with('-')).then_some(base)
}
