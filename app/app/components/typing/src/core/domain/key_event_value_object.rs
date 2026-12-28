//! One key pressed or released inside a test.

use super::key_kind_enum::KeyKindEnum;
use super::key_place_value_object::KeyPlaceValueObject;
use super::typed_key_value_object::TypedKeyValueObject;

/// Everything known about one press or release.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyEventValueObject {
    /// The number of the event in its test.
    pub seq: u32,
    pub kind: KeyKindEnum,
    /// Milliseconds since the first letter of the test.
    pub at_ms: u32,
    /// The letter of the text at this place.
    pub expected: char,
    pub typed: TypedKeyValueObject,
    pub place: KeyPlaceValueObject,
    /// The press types again a place that held a mistake.
    pub correction: bool,
}

impl KeyEventValueObject {
    pub(crate) fn is_press(&self) -> bool {
        self.kind == KeyKindEnum::Press
    }

    /// A press that gave a letter.
    pub(crate) fn is_letter_press(&self) -> bool {
        self.is_press() && self.typed.letter().is_some()
    }

    /// A press that gave the letter of the text.
    pub(crate) fn is_right_press(&self) -> bool {
        self.is_press() && self.typed.letter() == Some(self.expected)
    }
}

#[cfg(test)]
#[path = "key_event_value_object_test.rs"]
mod key_event_value_object_test;
