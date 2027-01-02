//! The words a test is made of.

use std::collections::BTreeSet;

use super::word_frequencies_value_object::{PLAIN, WordFrequenciesValueObject};

/// A list of different words with their frequencies; it holds at least one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WordListValueObject {
    words: Vec<String>,
    frequencies: WordFrequenciesValueObject,
}

impl WordListValueObject {
    /// Keeps each word once, without the spaces around it. An entry that is empty or
    /// has a space inside is no word. Gives nothing when no word is left. Every word is
    /// equally frequent.
    pub fn from_entries<'a>(entries: impl IntoIterator<Item = &'a str>) -> Option<Self> {
        Self::from_frequencies(entries.into_iter().map(|entry| (entry, PLAIN)))
    }

    /// The same from entries that each come with how often the word stands in text.
    pub fn from_frequencies<'a>(entries: impl IntoIterator<Item = (&'a str, u64)>) -> Option<Self> {
        let entries: Vec<(&str, u64)> = entries
            .into_iter()
            .map(|(entry, frequency)| (entry.trim(), frequency))
            .filter(|(entry, _)| !entry.is_empty() && !entry.contains(char::is_whitespace))
            .collect();
        let words: BTreeSet<&str> = entries.iter().map(|&(word, _)| word).collect();
        (!words.is_empty()).then(|| Self {
            words: words.into_iter().map(str::to_owned).collect(),
            frequencies: WordFrequenciesValueObject::from_pairs(entries),
        })
    }

    #[must_use]
    pub fn words(&self) -> &[String] {
        &self.words
    }

    pub(crate) fn frequencies(&self) -> &WordFrequenciesValueObject {
        &self.frequencies
    }
}

#[cfg(test)]
#[path = "word_list_value_object_test.rs"]
mod word_list_value_object_test;
