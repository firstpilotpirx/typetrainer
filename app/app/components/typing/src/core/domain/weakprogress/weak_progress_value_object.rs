//! The progress of the weak spots of a period.

use super::weak_kind_value_object::WeakKindValueObject;

/// Each kind apart.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct WeakProgressValueObject {
    pub(crate) letters: WeakKindValueObject,
    pub(crate) combinations: WeakKindValueObject,
    pub(crate) words: WeakKindValueObject,
}

impl WeakProgressValueObject {
    /// The same progress with the first rows of each kind only.
    pub(crate) fn first(self, rows: usize) -> Self {
        Self {
            letters: self.letters.first(rows),
            combinations: self.combinations.first(rows),
            words: self.words.first(rows),
        }
    }
}

#[cfg(test)]
#[path = "weak_progress_value_object_test.rs"]
mod weak_progress_value_object_test;
