//! Which mistakes the user wants to train.

use crate::core::domain::practice::practice_kind_enum::PracticeKindEnum;

/// The worst mistakes of the common kinds together, or those of one kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LadderWishEnum {
    All,
    Kind(PracticeKindEnum),
}

#[cfg(test)]
#[path = "ladder_wish_enum_test.rs"]
mod ladder_wish_enum_test;
