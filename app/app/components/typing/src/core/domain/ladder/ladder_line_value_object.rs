//! One line of practice by steps.

use super::ladder_step_enum::LadderStepEnum;
use crate::core::domain::weakspot::spot_key_value_object::SpotKeyValueObject;

/// The mistake a line trains, its step and the words to type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LadderLineValueObject {
    pub spot: SpotKeyValueObject,
    pub step: LadderStepEnum,
    pub words: Vec<String>,
}

#[cfg(test)]
#[path = "ladder_line_value_object_test.rs"]
mod ladder_line_value_object_test;
