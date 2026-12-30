//! What happened at every typed place of a test.

use std::collections::HashMap;

use super::typed_place_enum::TypedPlaceEnum;
use crate::core::domain::key_event_value_object::KeyEventValueObject;
use crate::core::domain::key_place_value_object::KeyPlaceValueObject;

/// The typed places, and the expected and typed letter of each mistake.
#[derive(Debug, Default)]
pub(crate) struct TypedPlacesValueObject {
    places: HashMap<KeyPlaceValueObject, TypedPlaceEnum>,
    mistakes: Vec<(char, char)>,
}

impl TypedPlacesValueObject {
    /// The places after these presses. Of wrong letters that follow each other only the first is
    /// a mistake, until a right letter or a Backspace.
    pub(crate) fn after<'a>(presses: impl IntoIterator<Item = &'a KeyEventValueObject>) -> Self {
        let mut typed = Self::default();
        let mut slipping = false;
        for press in presses {
            if press.typed.is_backspace() {
                slipping = false;
            } else if let Some(letter) = press.typed.letter() {
                typed.add(press, letter, slipping);
                slipping = !press.is_right_press();
            }
        }
        typed
    }

    fn add(&mut self, press: &KeyEventValueObject, letter: char, slipping: bool) {
        if press.is_right_press() {
            let before = self.places.get(&press.place).copied();
            let after = TypedPlaceEnum::after_right(before, press.at_ms);
            self.places.insert(press.place, after);
        } else if slipping {
            self.places
                .entry(press.place)
                .or_insert(TypedPlaceEnum::Uncounted);
        } else {
            self.places.insert(press.place, TypedPlaceEnum::Mistaken);
            self.mistakes.push((press.expected, letter));
        }
    }

    pub(crate) fn at(&self, word: u32, position: u32) -> Option<TypedPlaceEnum> {
        self.places
            .get(&KeyPlaceValueObject { word, position })
            .copied()
    }

    /// How many words were begun.
    pub(crate) fn words(&self) -> usize {
        let last = self.places.keys().map(|place| place.word).max();
        last.and_then(|word| usize::try_from(word).ok())
            .map_or(0, |word| word + 1)
    }

    pub(crate) fn mistakes(&self) -> &[(char, char)] {
        &self.mistakes
    }
}

#[cfg(test)]
#[path = "typed_places_value_object_test.rs"]
mod typed_places_value_object_test;
