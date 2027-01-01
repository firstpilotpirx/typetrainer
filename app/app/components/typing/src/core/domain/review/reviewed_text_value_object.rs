//! The text of a test while its presses are read.

use std::collections::{BTreeMap, HashSet};

use super::marked_run_value_object::MarkedRunValueObject;
use super::place_mark_enum::PlaceMarkEnum;
use crate::core::domain::key_event_value_object::KeyEventValueObject;
use crate::core::domain::key_place_value_object::KeyPlaceValueObject;

/// The filled places with the letter of the text and whether it was typed right, and every place
/// that ever held a wrong letter.
#[derive(Debug, Default)]
pub(crate) struct ReviewedTextValueObject {
    filled: BTreeMap<KeyPlaceValueObject, (char, bool)>,
    slipped: HashSet<KeyPlaceValueObject>,
}

impl ReviewedTextValueObject {
    /// Takes in the press of a letter.
    pub(crate) fn fill(&mut self, press: &KeyEventValueObject) {
        let right = press.is_right_press();
        self.filled.insert(press.place, (press.expected, right));
        if !right {
            self.slipped.insert(press.place);
        }
    }

    /// Takes the letter of a place away; tells whether it held one.
    pub(crate) fn erase(&mut self, place: KeyPlaceValueObject) -> bool {
        self.filled.remove(&place).is_some()
    }

    /// Whether the place holds the right letter.
    pub(crate) fn is_right(&self, place: KeyPlaceValueObject) -> bool {
        self.filled.get(&place).is_some_and(|&(_, right)| right)
    }

    /// The filled places in the order of the text.
    pub(crate) fn runs(&self) -> Vec<MarkedRunValueObject> {
        MarkedRunValueObject::join(self.filled.iter().map(|(place, &(letter, right))| {
            let slipped = self.slipped.contains(place);
            (letter, PlaceMarkEnum::of(right, slipped))
        }))
    }
}

#[cfg(test)]
#[path = "reviewed_text_value_object_test.rs"]
mod reviewed_text_value_object_test;
