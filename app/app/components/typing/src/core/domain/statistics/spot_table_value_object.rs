//! The letters, combinations or words of a period.

use super::spot_row_value_object::SpotRowValueObject;
use crate::core::domain::weakspot::samples_value_object::SamplesValueObject;
use crate::core::domain::weakspot::spot_key_value_object::SpotKeyValueObject;

/// The spots with enough samples, the smallest share of right ones first.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct SpotTableValueObject {
    count: usize,
    rows: Vec<SpotRowValueObject>,
}

impl SpotTableValueObject {
    /// The table of these spots; one with too few samples is left out.
    pub(crate) fn from_samples(mut spots: Vec<(&SpotKeyValueObject, SamplesValueObject)>) -> Self {
        spots.retain(|(key, samples)| samples.all() >= key.fewest_samples());
        spots.sort_by(|(key, samples), (other, others)| {
            samples
                .compare_share(*others)
                .then_with(|| key.order(other))
        });
        let row = |(key, samples): (&SpotKeyValueObject, SamplesValueObject)| SpotRowValueObject {
            name: key.name.clone(),
            right: samples.right_share(),
            speed: samples.speed(),
        };
        Self {
            count: spots.len(),
            rows: spots.into_iter().map(row).collect(),
        }
    }

    /// The same table with its first rows only; it still tells how many there are.
    pub(crate) fn first(mut self, rows: usize) -> Self {
        self.rows.truncate(rows);
        self
    }

    /// How many spots there are, with those whose row is left out.
    pub(crate) fn count(&self) -> usize {
        self.count
    }

    pub(crate) fn rows(&self) -> &[SpotRowValueObject] {
        &self.rows
    }
}

#[cfg(test)]
#[path = "spot_table_value_object_test.rs"]
mod spot_table_value_object_test;
