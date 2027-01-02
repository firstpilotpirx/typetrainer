//! How long a test lasts.

const SHORTEST_SECONDS: u16 = 10;
const LONGEST_SECONDS: u16 = 300;
/// A lesson ends by itself; an hour only ends one the user left open.
const LESSON_SECONDS: u16 = 3_600;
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

    /// The length of a start; only a lesson can have its own.
    #[must_use]
    pub fn of_start(seconds: u16, is_lesson: bool) -> Option<Self> {
        if is_lesson && seconds == LESSON_SECONDS {
            return Some(Self::of_lesson());
        }
        Self::from_seconds(seconds)
    }

    #[must_use]
    pub fn of_lesson() -> Self {
        Self(LESSON_SECONDS)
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
