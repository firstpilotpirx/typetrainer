//! How often words stand in real text.

use std::collections::HashMap;

/// What a word counts when nobody knows how often it stands in text.
pub(crate) const PLAIN: u64 = 1;

/// The frequencies of the words in small letters.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct WordFrequenciesValueObject(HashMap<String, u64>);

impl WordFrequenciesValueObject {
    /// A word that comes again, also with other capitals, keeps its highest frequency.
    pub(crate) fn from_pairs<'a>(pairs: impl IntoIterator<Item = (&'a str, u64)>) -> Self {
        let mut highest: HashMap<String, u64> = HashMap::new();
        for (word, frequency) in pairs {
            let known = highest.entry(word.to_lowercase()).or_default();
            *known = frequency.max(*known);
        }
        Self(highest)
    }

    /// The frequency of a word in small letters.
    pub(crate) fn of(&self, word: &str) -> u64 {
        self.0.get(word).copied().unwrap_or(PLAIN)
    }
}

#[cfg(test)]
#[path = "word_frequencies_value_object_test.rs"]
mod word_frequencies_value_object_test;
