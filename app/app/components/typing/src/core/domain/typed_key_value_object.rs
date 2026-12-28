//! What a key gave.

const BACKSPACE: &str = "Backspace";
/// The keys that are recorded by their name.
const NAMES: [&str; 7] = [
    BACKSPACE, "Dead", "Shift", "Control", "Alt", "Meta", "Other",
];

/// One letter, or the name of a key that gives none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypedKeyValueObject(String);

impl TypedKeyValueObject {
    /// The key of that text, when it is one letter or a known name.
    #[must_use]
    pub fn from_text(text: &str) -> Option<Self> {
        let known = single(text).is_some() || NAMES.contains(&text);
        known.then(|| Self(text.to_owned()))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The letter, the space included; a named key has none.
    pub(crate) fn letter(&self) -> Option<char> {
        single(&self.0)
    }

    pub(crate) fn is_backspace(&self) -> bool {
        self.0 == BACKSPACE
    }
}

fn single(text: &str) -> Option<char> {
    let mut letters = text.chars();
    letters
        .next()
        .filter(|letter| letters.next().is_none() && !letter.is_control())
}

#[cfg(test)]
#[path = "typed_key_value_object_test.rs"]
mod typed_key_value_object_test;
