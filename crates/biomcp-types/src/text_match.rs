//! Text boundaries shared by query validation and source matching.

/// Nonempty runs of Unicode letters and numbers in their original spelling.
pub fn alphanumeric_words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
}

#[cfg(test)]
mod tests {
    use super::alphanumeric_words;

    #[test]
    fn words_split_at_punctuation_and_keep_their_spelling() {
        assert_eq!(
            alphanumeric_words("  Élan--HER2 / β_7!").collect::<Vec<_>>(),
            ["Élan", "HER2", "β", "7"]
        );
        assert_eq!(alphanumeric_words(" / -- ").count(), 0);
    }
}
