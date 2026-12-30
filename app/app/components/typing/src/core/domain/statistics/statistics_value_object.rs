//! The statistics of a period.

use super::progress_value_object::ProgressValueObject;
use super::spot_table_value_object::SpotTableValueObject;

/// How many tests were counted, how they went and what was typed in them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct StatisticsValueObject {
    pub(crate) tests: usize,
    pub(crate) progress: ProgressValueObject,
    pub(crate) letters: SpotTableValueObject,
    pub(crate) combinations: SpotTableValueObject,
    pub(crate) words: SpotTableValueObject,
}

impl StatisticsValueObject {
    /// The same statistics with the first rows of each table only.
    pub(crate) fn first(self, rows: usize) -> Self {
        Self {
            letters: self.letters.first(rows),
            combinations: self.combinations.first(rows),
            words: self.words.first(rows),
            ..self
        }
    }
}

#[cfg(test)]
#[path = "statistics_value_object_test.rs"]
mod statistics_value_object_test;
