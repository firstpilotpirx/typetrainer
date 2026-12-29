//! What one test says about the spots.

use std::collections::HashMap;

use super::samples_value_object::SamplesValueObject;
use super::spot_key_value_object::SpotKeyValueObject;

/// The samples of every spot of a test and its mixed up letters: expected, typed and how often.
#[derive(Debug, Default)]
pub(crate) struct TestSpotsValueObject {
    pub(crate) spots: HashMap<SpotKeyValueObject, SamplesValueObject>,
    pub(crate) mixed_up: HashMap<(char, char), u32>,
}

#[cfg(test)]
#[path = "test_spots_value_object_test.rs"]
mod test_spots_value_object_test;
