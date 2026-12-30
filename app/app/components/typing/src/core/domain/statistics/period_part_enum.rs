//! Where a test stands in a question.

/// In the period that was asked for, or in the one before it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PeriodPartEnum {
    Now,
    Before,
}

#[cfg(test)]
#[path = "period_part_enum_test.rs"]
mod period_part_enum_test;
