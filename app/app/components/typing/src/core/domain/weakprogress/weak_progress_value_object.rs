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
    pub(crate) fn first(mut self, rows: usize) -> Self {
        for kind in [&mut self.letters, &mut self.combinations, &mut self.words] {
            kind.cut(rows);
        }
        self
    }
}

#[cfg(test)]
#[path = "weak_progress_value_object_test.rs"]
mod weak_progress_value_object_test;
