//! How often a spot was typed, how often right and how fast.

use std::cmp::Ordering;

use crate::core::domain::figure_domain_service::FigureDomainService;
use crate::core::domain::spread_value_object::SpreadValueObject;

const PERCENT: u64 = 100;
/// One millisecond in microseconds.
const MILLISECOND_US: u64 = 1_000;
/// Under so many times there is no spread to measure.
const SPREAD_TIMES: u32 = 2;

/// Sums of the samples of one spot.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct SamplesValueObject {
    right: u32,
    all: u32,
    time_ms: u64,
    timed: u32,
    /// The sum of the squares of the times.
    squares: u64,
}

impl SamplesValueObject {
    /// One sample with the counted times of its letters.
    pub(crate) fn one(right: bool, times_ms: impl IntoIterator<Item = u32>) -> Self {
        let mut sample = Self {
            right: u32::from(right),
            all: 1,
            ..Self::default()
        };
        for time_ms in times_ms {
            sample.time_ms += u64::from(time_ms);
            sample.timed += 1;
            sample.squares += u64::from(time_ms) * u64::from(time_ms);
        }
        sample
    }

    pub(crate) fn add(&mut self, other: Self) {
        self.right += other.right;
        self.all += other.all;
        self.time_ms += other.time_ms;
        self.timed += other.timed;
        self.squares += other.squares;
    }

    pub(crate) fn all(self) -> u32 {
        self.all
    }

    pub(crate) fn mistakes(self) -> u32 {
        self.all - self.right
    }

    /// Whether at least so many percent of the samples are right.
    pub(crate) fn reaches(self, percent: u64) -> bool {
        u64::from(self.right) * PERCENT >= percent * u64::from(self.all)
    }

    /// Compares the shares of right samples exactly.
    pub(crate) fn compare_share(self, other: Self) -> Ordering {
        let crossed = |one: Self, all: Self| u64::from(one.right) * u64::from(all.all);
        crossed(self, other).cmp(&crossed(other, self))
    }

    /// The share of right samples in thousandths of a percent.
    pub(crate) fn right_share(self) -> u32 {
        FigureDomainService::share(u64::from(self.right), u64::from(self.all)).unwrap_or(0)
    }

    /// The average time in microseconds; nothing when no time was counted.
    pub(crate) fn time_us(self) -> Option<u64> {
        (self.time_ms * MILLISECOND_US).checked_div(u64::from(self.timed))
    }

    /// The average time in whole milliseconds.
    pub(crate) fn time_ms(self) -> Option<u32> {
        let time = self.time_ms.checked_div(u64::from(self.timed))?;
        time.try_into().ok()
    }

    /// Thousandths of a word per minute, from the average time of a letter.
    pub(crate) fn speed(self) -> Option<u32> {
        FigureDomainService::speed(u64::from(self.timed), self.time_ms)
    }

    /// How even the times are, in thousandths of a percent; nothing with too few times.
    pub(crate) fn consistency(self) -> Option<u32> {
        let numbers = SpreadValueObject {
            count: u128::from(self.timed),
            sum: u128::from(self.time_ms),
            squares: u128::from(self.squares),
        };
        (self.timed >= SPREAD_TIMES)
            .then(|| FigureDomainService::consistency(numbers))
            .flatten()
    }
}

#[cfg(test)]
#[path = "samples_value_object_test.rs"]
mod samples_value_object_test;
