//! One mistake of a test.

/// A row of wrong letters, as the review lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MistakeValueObject {
    /// The word it began in.
    pub(crate) word: String,
    /// The place in the word where it began.
    pub(crate) at: u32,
    /// The letters of the text at the wrong places, up to the end of the word.
    pub(crate) needed: String,
    /// The letters typed at those places.
    pub(crate) typed: String,
    /// How many letters were erased to correct it.
    pub(crate) erased: u32,
    pub(crate) corrected: bool,
}

#[cfg(test)]
#[path = "mistake_value_object_test.rs"]
mod mistake_value_object_test;
