//! What happened at every typed place of a test.

use std::collections::HashMap;

use super::typed_place_enum::TypedPlaceEnum;
use super::typed_press_enum::TypedPressEnum;
use crate::core::domain::key_event_value_object::KeyEventValueObject;
use crate::core::domain::key_place_value_object::KeyPlaceValueObject;

/// The typed places, and the expected and typed letter of each mistake.
#[derive(Debug, Default)]
pub(crate) struct TypedPlacesValueObject {
    places: HashMap<KeyPlaceValueObject, TypedPlaceEnum>,
    mistakes: Vec<(char, char)>,
}

impl TypedPlacesValueObject {
    /// The places after these presses.
    pub(crate) fn after<'a>(presses: impl IntoIterator<Item = &'a KeyEventValueObject>) -> Self {
        let mut typed = Self::default();
        for (press, did) in TypedPressEnum::each(presses) {
            typed.add(press, did);
        }
        typed
    }

    fn add(&mut self, press: &KeyEventValueObject, did: TypedPressEnum) {
        let before = self.places.get(&press.place).copied();
        if let Some(after) = TypedPlaceEnum::after(before, did, press.at_ms) {
            self.places.insert(press.place, after);
        }
        self.mistakes.extend(mixed_up(press, did));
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

/// The expected and the typed letter of a mistake.
fn mixed_up(press: &KeyEventValueObject, did: TypedPressEnum) -> Option<(char, char)> {
    let letter = press.typed.letter()?;
    (did == TypedPressEnum::Mistake).then_some((press.expected, letter))
}

#[cfg(test)]
#[path = "typed_places_value_object_test.rs"]
mod typed_places_value_object_test;
