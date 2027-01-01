//! One weak spot of a period.

use super::weak_state_enum::WeakStateEnum;

/// A letter, combination or word with its shares of right ones in thousandths of a percent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct WeakRowValueObject {
    pub(crate) name: String,
    /// When the period began, or when the spot became weak in it.
    pub(crate) then: u32,
    pub(crate) now: u32,
    pub(crate) state: WeakStateEnum,
}

#[cfg(test)]
#[path = "weak_row_value_object_test.rs"]
mod weak_row_value_object_test;
