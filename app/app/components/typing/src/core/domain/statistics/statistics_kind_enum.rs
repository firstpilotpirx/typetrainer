//! Which typing the statistics count.

use crate::core::domain::test_start_value_object::TestStartValueObject;

/// Normal tests or practice, each apart; both together only for the weak spots.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StatisticsKindEnum {
    Tests,
    Practice,
    Both,
}

impl StatisticsKindEnum {
    pub(crate) fn holds(self, start: &TestStartValueObject) -> bool {
        match self {
            Self::Tests => !start.is_practice(),
            Self::Practice => start.is_practice(),
            Self::Both => true,
        }
    }
}

#[cfg(test)]
#[path = "statistics_kind_enum_test.rs"]
mod statistics_kind_enum_test;
