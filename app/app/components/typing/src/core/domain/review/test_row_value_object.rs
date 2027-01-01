//! One test in the list.

use super::reviewed_test_value_object::ReviewedTestValueObject;
use crate::core::domain::start_time_value_object::StartTimeValueObject;
use crate::core::domain::test_id_value_object::TestIdValueObject;

/// A test with its figures, in thousandths, and its mistakes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TestRowValueObject {
    pub(crate) test: TestIdValueObject,
    pub(crate) started_at: StartTimeValueObject,
    /// The whole seconds its results cover.
    pub(crate) seconds: u32,
    /// Words per minute.
    pub(crate) speed: u32,
    /// Percent.
    pub(crate) accuracy: u32,
    pub(crate) mistakes: u32,
    /// The mistakes left wrong.
    pub(crate) left: u32,
}

impl TestRowValueObject {
    pub(crate) fn new(test: TestIdValueObject, reviewed: ReviewedTestValueObject) -> Self {
        let corrections = reviewed.review.corrections;
        Self {
            test,
            started_at: reviewed.started_at,
            seconds: reviewed.seconds,
            speed: reviewed.speed,
            accuracy: reviewed.accuracy,
            mistakes: corrections.mistakes,
            left: corrections.left(),
        }
    }
}

#[cfg(test)]
#[path = "test_row_value_object_test.rs"]
mod test_row_value_object_test;
