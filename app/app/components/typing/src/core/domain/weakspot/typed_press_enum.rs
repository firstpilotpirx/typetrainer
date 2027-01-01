//! What one press did to the text.

use crate::core::domain::key_event_value_object::KeyEventValueObject;

/// Of wrong letters that follow each other only the first is a mistake, until a right letter or a
/// Backspace.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TypedPressEnum {
    Right,
    Mistake,
    /// A wrong letter right after another one.
    Following,
    /// A Backspace.
    Erased,
    /// A key without a letter.
    Named,
}

impl TypedPressEnum {
    /// Every press with what it did.
    pub(crate) fn each<'a>(
        presses: impl IntoIterator<Item = &'a KeyEventValueObject>,
    ) -> impl Iterator<Item = (&'a KeyEventValueObject, Self)> {
        let mut slipping = false;
        presses.into_iter().map(move |press| {
            let did = Self::of(press, slipping);
            slipping = match did {
                Self::Mistake | Self::Following => true,
                Self::Right | Self::Erased => false,
                Self::Named => slipping,
            };
            (press, did)
        })
    }

    fn of(press: &KeyEventValueObject, slipping: bool) -> Self {
        if press.typed.is_backspace() {
            Self::Erased
        } else if press.typed.letter().is_none() {
            Self::Named
        } else if press.is_right_press() {
            Self::Right
        } else if slipping {
            Self::Following
        } else {
            Self::Mistake
        }
    }
}

#[cfg(test)]
#[path = "typed_press_enum_test.rs"]
mod typed_press_enum_test;
