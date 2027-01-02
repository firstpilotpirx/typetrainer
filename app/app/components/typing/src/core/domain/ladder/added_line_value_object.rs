//! The answer to a finished line.

use super::ladder_line_value_object::LadderLineValueObject;

/// The next line, and the share of the last finished one in thousandths of a percent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct AddedLineValueObject {
    pub(crate) line: LadderLineValueObject,
    /// Nothing while no line is finished.
    pub(crate) last_right: Option<u32>,
    /// Whether the lesson is over; then the line is the last one the user has.
    pub(crate) done: bool,
}

#[cfg(test)]
#[path = "added_line_value_object_test.rs"]
mod added_line_value_object_test;
