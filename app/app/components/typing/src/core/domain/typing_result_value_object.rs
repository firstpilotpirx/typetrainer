//! The results of a test.

use super::ladder::trained_mistake_value_object::TrainedMistakeValueObject;
use super::speed_point_value_object::SpeedPointValueObject;

/// How the user typed one test; every figure is in thousandths.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TypingResultValueObject {
    /// Words of 5 letters per minute.
    pub(crate) speed: u32,
    /// Percent of the letter presses that were right.
    pub(crate) accuracy: u32,
    /// Percent; 100 for an even speed.
    pub(crate) consistency: u32,
    pub(crate) speed_by_time: Vec<SpeedPointValueObject>,
    /// How far every mistake came; only for practice by steps.
    pub(crate) trained: Option<Vec<TrainedMistakeValueObject>>,
}

#[cfg(test)]
#[path = "typing_result_value_object_test.rs"]
mod typing_result_value_object_test;
