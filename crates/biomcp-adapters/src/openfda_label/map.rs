use super::raw::Record as RawRecord;
use biodata::{Attribution, DrugIdentityLevel, DrugLabelReference, PartialDate, Text};
use biomcp_fetch::RequestError;
use biomcp_types::{DrugCard, DrugHeader, DrugSection, DrugSource};
impl RawRecord {
    fn url(&self) -> Result<Text, RequestError> {
        format!(
            "https://dailymed.nlm.nih.gov/dailymed/drugInfo.cfm?setid={}",
            self.set_id
        )
        .parse()
        .map_err(|_| biomcp_fetch::bad_reply(biomcp_types::Source::OpenfdaLabel, Some(200)))
    }
    /// Identity comes from the SPL endpoint; no name or field-shape identity join occurs.
    pub(super) fn header(&self) -> Result<DrugHeader, RequestError> {
        self.check()
            .map_err(|_| biomcp_fetch::bad_reply(biomcp_types::Source::OpenfdaLabel, Some(200)))?;
        // Display order: brand, generic, then the product name the label's own text
        // prints; a label with none has no name, never its set ID as one (1060).
        let name = match self
            .openfda
            .brand_name
            .iter()
            .chain(&self.openfda.generic_name)
            .flatten()
            .next()
        {
            Some(name) => Some(name.clone().into()),
            None => self.text_name()?,
        };
        Ok(DrugHeader {
            name_resolution: None,
            matched_name: None,
            matched_sentence: None,
            currency_notice: None,
            id: self.set_id.clone(),
            source: DrugSource::OpenfdaLabel,
            version: self.version.clone(),
            effective_date: self.effective_time,
            application_numbers: self
                .openfda
                .application_number
                .iter()
                .flatten()
                .cloned()
                .map(Into::into)
                .collect(),
            route: Box::default(),
            name,
            identity_level: DrugIdentityLevel::SplSet,
            r#type: None,
            url: Some(self.url()?),
        })
    }
    /// Version and revision ID remain source-scoped and separate from the set ID.
    pub(super) fn reference(&self) -> Result<DrugLabelReference, RequestError> {
        self.check()
            .map_err(|_| biomcp_fetch::bad_reply(biomcp_types::Source::OpenfdaLabel, Some(200)))?;
        let url = self.url()?;
        Ok(DrugLabelReference {
            id: self.set_id.clone(),
            version: self.version.clone(),
            revised: self.effective_time,
            url: Some(url.clone()),
            attribution: Attribution {
                approved: None,
                published: None,
                source: "openfda-label".parse().map_err(|_| {
                    biomcp_fetch::bad_reply(biomcp_types::Source::OpenfdaLabel, Some(200))
                })?,
                record: Some(self.id.to_string().parse().map_err(|_| {
                    biomcp_fetch::bad_reply(biomcp_types::Source::OpenfdaLabel, Some(200))
                })?),
                version: self.version.clone(),
                release: None,
                submitter: None,
                evaluated: None,
                url: Some(url),
            },
        })
    }
    /// An identity-only card does not copy any clinical text or authorization facts.
    pub(super) fn card(&self, retrieved: Option<PartialDate>) -> Result<DrugCard, RequestError> {
        let alternate_names = self
            .openfda
            .brand_name
            .iter()
            .flatten()
            .chain(self.openfda.generic_name.iter().flatten())
            .cloned()
            .map(Into::into)
            .collect();
        Ok(DrugCard {
            header: self.header()?,
            alternate_names,
            official_names: Box::default(),
            cross_references: Box::default(),
            parents: Box::default(),
            products: Box::default(),
            formulations: Box::default(),
            version: self.version.clone(),
            updated: self.effective_time,
            retrieved,
            available_sections: if super::HEADINGS
                .iter()
                .any(|name| self.parts(name).is_some())
            {
                vec![DrugSection::Label].into()
            } else {
                Box::default()
            },
            next: Box::default(),
        })
    }
}

/// Who holds a label, best first when several labels share one name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum LabelHolder {
    /// A new drug or biologic application (NDA or BLA) label under a brand name of its own.
    Brand,
    /// Another NDA or BLA label, such as an authorized generic sold under the generic name.
    Application,
    /// A generic (ANDA) or unapproved label.
    Other,
}
/// The facts a name get uses to choose among labels sharing one name.
#[derive(Clone, Copy, Debug)]
pub struct LabelChoice {
    /// Who holds the label.
    pub holder: LabelHolder,
    /// Whether openFDA marks the label as its original packager's; a repackager's copy of the
    /// holder's label is not, and can lag the holder's text.
    pub original: bool,
    /// Distinct numbered indications (1.1, 1.2, …) in the indications section; 0 when unnumbered.
    pub indications: u32,
}
/// Count distinct subsection numbers 1.1 to 1.99 in the indications text, skipping those inside
/// longer numbers such as 11.2 or 1.2.3.
fn numbered_indications(parts: &[String]) -> u32 {
    let mut seen = std::collections::BTreeSet::new();
    for part in parts {
        for (at, _) in part.match_indices("1.") {
            let before = part.get(..at).and_then(|head| head.chars().next_back());
            if before.is_some_and(|c| c.is_ascii_digit() || c == '.') {
                continue;
            }
            let rest = part.get(at + 2..).unwrap_or("");
            let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
            let mut after = rest.chars().skip(digits.len());
            let longer =
                after.next() == Some('.') && after.next().is_some_and(|c| c.is_ascii_digit());
            if (1..=2).contains(&digits.len()) && !digits.starts_with('0') && !longer {
                seen.insert(digits);
            }
        }
    }
    seen.len() as u32
}

/// Accepted SPL record whose provider fields remain private to the adapter.
#[derive(Debug)]
pub struct Record(pub(super) super::raw::Record);
impl Record {
    /// Map the native identity and optional name.
    pub fn header(&self) -> Result<DrugHeader, RequestError> {
        self.0.header()
    }
    /// The identity a label read shows: the header plus the routes openFDA states, so labels
    /// sharing one name (an oral tablet, a topical solution) can be told apart. openFDA label
    /// records carry no structured dosage form.
    pub fn label_header(&self) -> Result<DrugHeader, RequestError> {
        let mut header = self.0.header()?;
        header.route = self
            .0
            .openfda
            .route
            .iter()
            .flatten()
            .cloned()
            .map(Into::into)
            .collect();
        Ok(header)
    }
    /// Whether a brand name begins with every word of the name and goes on, as WELLBUTRIN XL
    /// begins with Wellbutrin; only for a name no label carries whole. A label whose generic
    /// name also begins with the name is not a brand match: sacubitril is an ingredient of
    /// SACUBITRIL AND VALSARTAN, not a brand of it.
    pub fn brand_prefix(&self, name: &biodata::Text) -> bool {
        let asked: Vec<&str> = name.as_str().split_whitespace().collect();
        let begins = |value: &str, longer: bool| {
            let words: Vec<&str> = value.split_whitespace().collect();
            (!longer || words.len() > asked.len())
                && words.len() >= asked.len()
                && asked
                    .iter()
                    .zip(&words)
                    .all(|(a, w)| biomcp_types::DrugNameMatch::same_identity(w, a))
        };
        let names = &self.0.openfda;
        !names
            .generic_name
            .iter()
            .flatten()
            .any(|generic| begins(generic.as_str(), false))
            && names
                .brand_name
                .iter()
                .flatten()
                .any(|brand| begins(brand.as_str(), true))
    }
    /// Map a mechanism search row with all brands named by the same label.
    pub fn mechanism_header(&self) -> Result<DrugHeader, RequestError> {
        let mut header = self.0.header()?;
        if let Some(brands) = &self.0.openfda.brand_name
            && brands.len() > 1
        {
            let names: Vec<_> = brands.iter().map(|name| name.as_str()).collect();
            header.name = Some(Text::from_source(&names.join(", ")).map_err(|_| {
                biomcp_fetch::bad_reply(biomcp_types::Source::OpenfdaLabel, Some(200))
            })?);
        }
        Ok(header)
    }
    /// Map the source card and original retrieval date.
    pub fn card(&self, retrieved: Option<PartialDate>) -> Result<DrugCard, RequestError> {
        self.0.card(retrieved)
    }
    /// The label's recent major changes section, each native element as admitted text, with a
    /// problem for each element that cannot be admitted.
    pub fn recent_major_changes(&self) -> (Box<[Text]>, Vec<biomcp_types::Problem>) {
        self.0.recent_major_changes()
    }
    /// Whether a supported heading has native text.
    pub fn has_heading(&self, heading: &str) -> bool {
        self.0.parts(heading).is_some()
    }
    /// Complete brand identity or generic matching under the fixed single-term rule.
    pub fn exact_name_match(&self, name: &biodata::Text) -> Option<biomcp_types::DrugNameMatch> {
        let exact = |names: &Option<Vec<crate::native_text::NativeText>>| {
            names
                .iter()
                .flatten()
                .any(|n| biomcp_types::DrugNameMatch::same_identity(n.as_str(), name.as_str()))
        };
        let generic = self
            .0
            .openfda
            .generic_name
            .iter()
            .flatten()
            .any(|n| biomcp_types::DrugNameMatch::generic_name(n.as_str(), name.as_str()));
        biomcp_types::DrugNameMatch::from_fields(
            exact(&self.0.openfda.brand_name) && !exact(&self.0.openfda.generic_name),
            generic,
        )
    }
    /// What orders labels that share one name: the application holding the label, whether it
    /// carries a brand name of its own, whether its original packager filed it, and how many numbered indications (1.1, 1.2, …) it lists.
    pub fn choice(&self) -> LabelChoice {
        let names = &self.0.openfda;
        let application = names
            .application_number
            .iter()
            .flatten()
            .any(|n| n.as_str().starts_with("NDA") || n.as_str().starts_with("BLA"));
        let own_brand = names.brand_name.iter().flatten().any(|brand| {
            !names.generic_name.iter().flatten().any(|generic| {
                biomcp_types::DrugNameMatch::same_identity(brand.as_str(), generic.as_str())
            })
        });
        LabelChoice {
            holder: match (application, own_brand) {
                (true, true) => LabelHolder::Brand,
                (true, false) => LabelHolder::Application,
                (false, _) => LabelHolder::Other,
            },
            original: names.is_original_packager.iter().flatten().any(|v| *v),
            indications: self
                .0
                .parts("indications_and_usage")
                .map_or(0, numbered_indications),
        }
    }
    /// The first sentence of a heading that holds a phrase's words in order, as openFDA matches them.
    pub fn sentence(&self, heading: &str, phrase: &str) -> Result<Option<Text>, RequestError> {
        self.0.sentence(heading, phrase)
    }
    /// Preserve search's existing complete-name and spacing normalization.
    pub fn name_match(&self, name: &biodata::Text) -> Option<biomcp_types::DrugNameMatch> {
        self.0.name_match(name)
    }
    /// Map bounded original label fragments.
    pub fn label(
        &self,
        heading: &str,
        offset: u32,
        limit: u32,
        budget: usize,
    ) -> Result<Option<biomcp_types::DrugLabelText>, RequestError> {
        self.0.label(heading, offset, limit, budget)
    }
}
