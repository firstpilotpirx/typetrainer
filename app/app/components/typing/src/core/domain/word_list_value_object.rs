//! The words a test is made of.

use std::collections::BTreeSet;

/// A list of different words; it holds at least one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WordListValueObject(Vec<String>);

impl WordListValueObject {
    /// Keeps each word once, without the spaces around it. An entry that is empty or
    /// has a space inside is no word. Gives nothing when no word is left.
    pub fn from_entries<'a>(entries: impl IntoIterator<Item = &'a str>) -> Option<Self> {
        let words: BTreeSet<&str> = entries
            .into_iter()
            .map(str::trim)
            .filter(|entry| !entry.is_empty() && !entry.contains(char::is_whitespace))
            .collect();
        (!words.is_empty()).then(|| Self(words.into_iter().map(str::to_owned).collect()))
    }

    #[must_use]
    pub fn words(&self) -> &[String] {
        &self.0
    }
}

#[cfg(test)]
#[path = "word_list_value_object_test.rs"]
mod word_list_value_object_test;
