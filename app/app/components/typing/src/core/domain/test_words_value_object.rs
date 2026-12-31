//! The words of one test.

/// The words of a test, in the order they are typed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestWordsValueObject(Vec<String>);

impl TestWordsValueObject {
    #[must_use]
    pub fn new(words: Vec<String>) -> Self {
        Self(words)
    }

    /// Puts more words at the end.
    pub(crate) fn extend(&mut self, words: &[String]) {
        self.0.extend_from_slice(words);
    }

    #[must_use]
    pub fn words(&self) -> &[String] {
        &self.0
    }
}

#[cfg(test)]
#[path = "test_words_value_object_test.rs"]
mod test_words_value_object_test;
