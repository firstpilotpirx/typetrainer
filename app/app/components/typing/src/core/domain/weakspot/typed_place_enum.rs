//! What happened at one place of the text.

use super::typed_press_enum::TypedPressEnum;

/// How the letter of a place was typed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TypedPlaceEnum {
    /// The place held a mistake, corrected or not.
    Mistaken,
    /// The place holds only a wrong letter that followed another one.
    Uncounted,
    /// Right without a mistake, but typed more than once.
    TypedAgain,
    /// Right at the first try, at that millisecond.
    FirstTry(u32),
}

impl TypedPlaceEnum {
    /// The place after a press at that millisecond; only a letter changes it.
    pub(crate) fn after(before: Option<Self>, did: TypedPressEnum, at_ms: u32) -> Option<Self> {
        match did {
            TypedPressEnum::Right => Some(Self::after_right(before, at_ms)),
            TypedPressEnum::Following => before.or(Some(Self::Uncounted)),
            TypedPressEnum::Mistake => Some(Self::Mistaken),
            TypedPressEnum::Erased | TypedPressEnum::Named => before,
        }
    }

    /// The place after a right letter.
    fn after_right(before: Option<Self>, at_ms: u32) -> Self {
        match before {
            None => Self::FirstTry(at_ms),
            Some(Self::Mistaken) => Self::Mistaken,
            Some(Self::Uncounted | Self::TypedAgain | Self::FirstTry(_)) => Self::TypedAgain,
        }
    }

    pub(crate) fn first_try_ms(self) -> Option<u32> {
        match self {
            Self::FirstTry(at_ms) => Some(at_ms),
            Self::Mistaken | Self::Uncounted | Self::TypedAgain => None,
        }
    }
}

#[cfg(test)]
#[path = "typed_place_enum_test.rs"]
mod typed_place_enum_test;
