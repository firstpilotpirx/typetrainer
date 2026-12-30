//! Which typing the statistics count.

use crate::core::domain::test_start_value_object::TestStartValueObject;

/// Normal tests or practice, never both together.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StatisticsKindEnum {
    Tests,
    Practice,
}

impl StatisticsKindEnum {
    pub(crate) fn holds(self, start: &TestStartValueObject) -> bool {
        match self {
            Self::Tests => start.practice.is_none(),
            Self::Practice => start.practice.is_some(),
        }
    }
}

#[cfg(test)]
#[path = "statistics_kind_enum_test.rs"]
mod statistics_kind_enum_test;
