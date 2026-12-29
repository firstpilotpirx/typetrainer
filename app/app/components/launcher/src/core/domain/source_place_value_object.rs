//! A place in the settings file.

/// A few characters of one line; lines and columns count from 1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SourcePlaceValueObject {
    pub(crate) line: usize,
    pub(crate) column: usize,
    pub(crate) length: usize,
    /// The text of the whole line.
    pub(crate) code: String,
}

impl SourcePlaceValueObject {
    /// The characters before the place, the place and the characters after it.
    pub(crate) fn parts(&self) -> (String, String, String) {
        let mut letters = self.code.chars();
        let before = letters.by_ref().take(self.column - 1).collect();
        let fault = letters.by_ref().take(self.length).collect();
        (before, fault, letters.collect())
    }
}

#[cfg(test)]
#[path = "source_place_value_object_test.rs"]
mod source_place_value_object_test;
