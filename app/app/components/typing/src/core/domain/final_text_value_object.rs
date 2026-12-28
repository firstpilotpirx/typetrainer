//! The text the user leaves behind.

use std::collections::HashMap;

use super::key_event_value_object::KeyEventValueObject;
use super::key_place_value_object::KeyPlaceValueObject;

/// What stands at every typed place, and whether it is right.
#[derive(Debug, Clone, Default)]
pub(crate) struct FinalTextValueObject(HashMap<KeyPlaceValueObject, bool>);

impl FinalTextValueObject {
    /// The text after these presses.
    pub(crate) fn after<'a>(presses: impl IntoIterator<Item = &'a KeyEventValueObject>) -> Self {
        let mut places = HashMap::new();
        for press in presses {
            if press.typed.is_backspace() {
                places.remove(&press.place);
            } else if press.is_letter_press() {
                places.insert(press.place, press.is_right_press());
            }
        }
        Self(places)
    }

    pub(crate) fn right_letters(&self) -> usize {
        self.0.values().filter(|&&right| right).count()
    }
}

#[cfg(test)]
#[path = "final_text_value_object_test.rs"]
mod final_text_value_object_test;
