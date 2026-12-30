//! What it takes to tell how even some numbers are.

/// How many numbers there are, and their sums.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SpreadValueObject {
    pub(crate) count: u128,
    pub(crate) sum: u128,
    /// The sum of the squares.
    pub(crate) squares: u128,
}

impl SpreadValueObject {
    pub(crate) fn of(numbers: &[u128]) -> Self {
        Self {
            count: numbers.iter().map(|_| 1).sum(),
            sum: numbers.iter().sum(),
            squares: numbers.iter().map(|number| number * number).sum(),
        }
    }
}

#[cfg(test)]
#[path = "spread_value_object_test.rs"]
mod spread_value_object_test;
