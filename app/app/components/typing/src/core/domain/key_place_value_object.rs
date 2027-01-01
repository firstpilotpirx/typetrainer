//! Where in the text a key belongs.

/// The index of a word in the test, then the place in the word; the space after a word is its
/// last place.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct KeyPlaceValueObject {
    pub word: u32,
    pub position: u32,
}

#[cfg(test)]
#[path = "key_place_value_object_test.rs"]
mod key_place_value_object_test;
