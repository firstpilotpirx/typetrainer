//! One row of a table.

/// A letter, combination or word with its numbers in thousandths.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SpotRowValueObject {
    pub(crate) name: String,
    /// Percent of the samples that were right.
    pub(crate) right: u32,
    /// Words per minute; nothing without a counted time.
    pub(crate) speed: Option<u32>,
}

#[cfg(test)]
#[path = "spot_row_value_object_test.rs"]
mod spot_row_value_object_test;
