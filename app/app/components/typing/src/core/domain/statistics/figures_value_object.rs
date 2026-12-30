//! The three numbers of the statistics.

use super::weighted_result_value_object::WeightedResultValueObject;
use crate::core::domain::weakspot::samples_value_object::SamplesValueObject;

/// Speed, accuracy and consistency in thousandths, as in the results of a test.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct FiguresValueObject {
    /// Words per minute; nothing for a spot without a counted time.
    pub(crate) speed: Option<u32>,
    /// Percent.
    pub(crate) accuracy: u32,
    /// Percent; nothing for a spot with too few counted times.
    pub(crate) consistency: Option<u32>,
}

impl FiguresValueObject {
    /// The averages of tests by their weight; nothing without a test.
    pub(crate) fn of_tests(tests: &[WeightedResultValueObject]) -> Option<Self> {
        Some(Self {
            speed: Some(average(tests, |test| test.speed)?),
            accuracy: average(tests, |test| test.accuracy)?,
            consistency: Some(average(tests, |test| test.consistency)?),
        })
    }

    /// The numbers of a spot from its samples in each test; nothing without a sample.
    pub(crate) fn of_spot(tests: &[SamplesValueObject]) -> Option<Self> {
        let mut all = SamplesValueObject::default();
        for &samples in tests {
            all.add(samples);
        }
        (all.all() > 0).then(|| Self {
            speed: all.speed(),
            accuracy: all.right_share(),
            consistency: all.consistency(),
        })
    }
}

/// The average of one figure by the weights; nothing without a test.
fn average(
    tests: &[WeightedResultValueObject],
    figure: fn(&WeightedResultValueObject) -> u32,
) -> Option<u32> {
    let weights: u64 = tests.iter().map(|test| u64::from(test.weight)).sum();
    let weighted =
        |test: &WeightedResultValueObject| u64::from(figure(test)) * u64::from(test.weight);
    let sum: u64 = tests.iter().map(weighted).sum();
    sum.checked_div(weights)?.try_into().ok()
}

#[cfg(test)]
#[path = "figures_value_object_test.rs"]
mod figures_value_object_test;
