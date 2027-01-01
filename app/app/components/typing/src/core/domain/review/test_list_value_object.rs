//! The tests of a period.

use super::corrections_value_object::CorrectionsValueObject;
use super::test_row_value_object::TestRowValueObject;

/// Each test, the newest first, and what the corrections of all of them cost.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct TestListValueObject {
    /// How many there are, with those whose row is left out.
    pub(crate) count: usize,
    pub(crate) corrections: CorrectionsValueObject,
    pub(crate) rows: Vec<TestRowValueObject>,
}

impl TestListValueObject {
    /// The same numbers with the newest tests only.
    pub(crate) fn first(mut self, rows: usize) -> Self {
        self.rows.truncate(rows);
        self
    }
}

#[cfg(test)]
#[path = "test_list_value_object_test.rs"]
mod test_list_value_object_test;
