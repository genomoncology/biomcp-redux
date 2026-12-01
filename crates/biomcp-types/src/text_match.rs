//! Text boundaries shared by query validation and source matching.

/// Nonempty runs of Unicode letters and numbers in their original spelling.
pub fn alphanumeric_words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
}
