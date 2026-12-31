//! Who picks the mistakes of practice by steps.

use super::ladder_wish_enum::LadderWishEnum;
use crate::core::domain::weakspot::spot_key_value_object::SpotKeyValueObject;

/// The trainer picks the worst ones, or the user names them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum LadderChoiceEnum {
    Worst(LadderWishEnum),
    Named(Vec<SpotKeyValueObject>),
}

#[cfg(test)]
#[path = "ladder_choice_enum_test.rs"]
mod ladder_choice_enum_test;
