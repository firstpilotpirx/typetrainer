//! What practice by steps trains.

use super::ladder_line_value_object::LadderLineValueObject;
use crate::core::domain::weakspot::spot_key_value_object::SpotKeyValueObject;

/// Every picked mistake in the order of the turns, and the lines made so far.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LadderStartValueObject {
    pub spots: Vec<SpotKeyValueObject>,
    pub lines: Vec<LadderLineValueObject>,
}

#[cfg(test)]
#[path = "ladder_start_value_object_test.rs"]
mod ladder_start_value_object_test;
