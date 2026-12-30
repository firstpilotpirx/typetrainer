//! What one test adds to the averages.

use crate::core::domain::typing_result_value_object::TypingResultValueObject;

/// The results of a test and their weight.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct WeightedResultValueObject {
    pub(crate) speed: u32,
    pub(crate) accuracy: u32,
    pub(crate) consistency: u32,
    /// The counted time in milliseconds, never 0.
    pub(crate) weight: u32,
}

impl WeightedResultValueObject {
    /// A test stopped at its first letter weighs a millisecond, so that it still counts.
    pub(crate) fn new(result: &TypingResultValueObject, counted_ms: u32) -> Self {
        Self {
            speed: result.speed,
            accuracy: result.accuracy,
            consistency: result.consistency,
            weight: counted_ms.max(1),
        }
    }
}

#[cfg(test)]
#[path = "weighted_result_value_object_test.rs"]
mod weighted_result_value_object_test;
