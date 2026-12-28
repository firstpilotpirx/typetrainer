//! How long a test lasts.

const SHORT_SECONDS: u16 = 60;
const LONG_SECONDS: u16 = 120;
/// Enough words for 300 words per minute.
const WORDS_PER_SECOND: usize = 5;

const MILLISECONDS: u32 = 1_000;

/// The lengths a test can have.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TestLengthEnum {
    Short,
    Long,
}

impl TestLengthEnum {
    /// The length of that many seconds, when a test can last so long.
    #[must_use]
    pub fn from_seconds(seconds: u16) -> Option<Self> {
        [Self::Short, Self::Long]
            .into_iter()
            .find(|length| length.seconds() == seconds)
    }

    #[must_use]
    pub fn seconds(self) -> u16 {
        match self {
            Self::Short => SHORT_SECONDS,
            Self::Long => LONG_SECONDS,
        }
    }

    pub(crate) fn milliseconds(self) -> u32 {
        u32::from(self.seconds()) * MILLISECONDS
    }

    /// How many words a test of this length gets.
    pub(crate) fn word_count(self) -> usize {
        usize::from(self.seconds()) * WORDS_PER_SECOND
    }
}

#[cfg(test)]
#[path = "test_length_enum_test.rs"]
mod test_length_enum_test;
