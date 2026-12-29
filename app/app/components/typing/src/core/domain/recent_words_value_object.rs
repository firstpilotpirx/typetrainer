//! The words the user typed lately.

use std::collections::VecDeque;

use super::test_words_value_object::TestWordsValueObject;

/// How many of the last typed tests count as recent.
const RECENT_TESTS: usize = 10;

/// The words of the last typed tests, the oldest test first.
#[derive(Debug, Clone, Default)]
pub(crate) struct RecentWordsValueObject(VecDeque<TestWordsValueObject>);

impl RecentWordsValueObject {
    /// Takes in the words of the test typed last; the oldest test makes room for it.
    pub(crate) fn add(&mut self, words: TestWordsValueObject) {
        self.0.push_back(words);
        if self.0.len() > RECENT_TESTS {
            self.0.pop_front();
        }
    }

    pub(crate) fn contains(&self, word: &str) -> bool {
        self.0
            .iter()
            .any(|test| test.words().iter().any(|typed| typed == word))
    }
}

#[cfg(test)]
#[path = "recent_words_value_object_test.rs"]
mod recent_words_value_object_test;
