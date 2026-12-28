//! The words the user typed lately.

use super::test_words_value_object::TestWordsValueObject;

/// How many of the last typed tests count as recent.
const RECENT_TESTS: usize = 10;

/// The words of the last typed tests, the oldest test first.
#[derive(Debug, Clone, Default)]
pub(crate) struct RecentWordsValueObject(Vec<TestWordsValueObject>);

impl RecentWordsValueObject {
    /// The recent words after these tests were typed, the oldest first.
    pub(crate) fn of(mut typed: Vec<TestWordsValueObject>) -> Self {
        typed.drain(..typed.len().saturating_sub(RECENT_TESTS));
        Self(typed)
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
