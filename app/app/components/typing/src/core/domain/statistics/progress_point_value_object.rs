//! One point of the progress.

use super::figures_value_object::FiguresValueObject;
use super::slot_enum::SlotEnum;

/// What is known about one slot in which something was typed: the three numbers, or another one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ProgressPointValueObject<F = FiguresValueObject> {
    /// The start time of the test, or the first day of the slot.
    pub(crate) from: String,
    pub(crate) slot: SlotEnum,
    pub(crate) figures: F,
}

#[cfg(test)]
#[path = "progress_point_value_object_test.rs"]
mod progress_point_value_object_test;
