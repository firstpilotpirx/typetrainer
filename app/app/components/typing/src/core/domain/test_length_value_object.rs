//! How long a test lasts.

const SHORTEST_SECONDS: u16 = 10;
const LONGEST_SECONDS: u16 = 300;
/// Enough words for 300 words per minute.
const WORDS_PER_SECOND: usize = 5;

const MILLISECONDS: u32 = 1_000;

/// A length a test can have, in whole seconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TestLengthValueObject(u16);

impl TestLengthValueObject {
    /// The length of that many seconds, when a test can last so long.
    #[must_use]
    pub fn from_seconds(seconds: u16) -> Option<Self> {
        (SHORTEST_SECONDS..=LONGEST_SECONDS)
            .contains(&seconds)
            .then_some(Self(seconds))
    }

    #[must_use]
    pub fn seconds(self) -> u16 {
        self.0
    }

    pub(crate) fn milliseconds(self) -> u32 {
        u32::from(self.0) * MILLISECONDS
    }

    /// How many words a test of this length gets.
    pub(crate) fn word_count(self) -> usize {
        usize::from(self.0) * WORDS_PER_SECOND
    }
}

#[cfg(test)]
#[path = "test_length_value_object_test.rs"]
mod test_length_value_object_test;
