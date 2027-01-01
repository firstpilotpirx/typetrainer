//! The weak spots of one kind in a period.

use super::weak_row_value_object::WeakRowValueObject;
use crate::core::domain::statistics::progress_point_value_object::ProgressPointValueObject;

/// The letters, the combinations or the words.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct WeakKindValueObject {
    /// How many are weak at the end of the period.
    pub(crate) weak: usize,
    /// How many of those shown were learned in the period.
    pub(crate) learned: usize,
    /// How many are weak at the end and were not when the period began.
    pub(crate) new: usize,
    /// Whether any spot had enough samples.
    pub(crate) judged: bool,
    /// The number of weak ones at the end of each slot, the oldest first.
    pub(crate) points: Vec<ProgressPointValueObject<usize>>,
    /// How many were weak in the period, with those whose row is left out.
    pub(crate) count: usize,
    /// The weak ones first, the smallest share now first, then the learned ones.
    pub(crate) rows: Vec<WeakRowValueObject>,
}

impl WeakKindValueObject {
    /// The same numbers with the first rows only.
    pub(crate) fn first(mut self, rows: usize) -> Self {
        self.rows.truncate(rows);
        self
    }
}

#[cfg(test)]
#[path = "weak_kind_value_object_test.rs"]
mod weak_kind_value_object_test;
