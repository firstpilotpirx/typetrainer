//! How far a mistake came in one practice.

use super::ladder_step_enum::LadderStepEnum;
use crate::core::domain::weakspot::spot_key_value_object::SpotKeyValueObject;

/// A trained mistake with the shares of its first and last line, in thousandths of a percent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TrainedMistakeValueObject {
    pub(crate) spot: SpotKeyValueObject,
    pub(crate) first_right: u32,
    /// For a passed mistake, of the line it passed with.
    pub(crate) last_right: u32,
    /// The step it is at.
    pub(crate) step: LadderStepEnum,
    pub(crate) passed: bool,
}

#[cfg(test)]
#[path = "trained_mistake_value_object_test.rs"]
mod trained_mistake_value_object_test;
