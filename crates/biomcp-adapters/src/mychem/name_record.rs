//! A MyChem row stating a typed name, read by the drug-name lookup only through its methods.

/// One source row stating a name, with the structure that row describes. The drug-name lookup
/// reads it only through these methods, to decide which record a typed name means.
#[derive(Debug)]
pub struct NameRecord(pub(super) NameRow);
/// The row's fields, private to this adapter.
#[derive(Debug)]
pub(crate) struct NameRow {
    /// Native row identifier.
    pub(crate) id: String,
    /// Structure identity; product rows have none and never count as another drug.
    pub(crate) structure: Option<String>,
    /// The drug's names, one per value; product names only for a row with no others.
    pub(crate) names: Vec<biodata::Text>,
    /// The main name each of the row's sources gives it, not its synonyms or products.
    pub(crate) preferred: Vec<String>,
    /// The synonyms the source types as official, which a name cap always keeps.
    pub(crate) official: Vec<String>,
}
impl NameRecord {
    /// Native row identifier.
    pub fn id(&self) -> &str {
        &self.0.id
    }
    /// Structure identity; product rows have none and never count as another drug.
    pub fn structure(&self) -> Option<&str> {
        self.0.structure.as_deref()
    }
    /// The drug's names, one per value; product names only for a row with no others.
    pub fn names(&self) -> &[biodata::Text] {
        &self.0.names
    }
    /// The main name each of the row's sources gives it, not its synonyms or products.
    pub fn preferred(&self) -> &[String] {
        &self.0.preferred
    }
    /// The synonyms the source types as official, which a name cap always keeps.
    pub fn official(&self) -> &[String] {
        &self.0.official
    }
}
