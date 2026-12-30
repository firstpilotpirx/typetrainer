//! The formulas behind the figures of tests and spots. All figures are whole numbers of
//! thousandths.

use super::spread_value_object::SpreadValueObject;

/// One letter in one millisecond, in thousandths of a word of 5 letters per minute.
const LETTER_PER_MS: u64 = 12_000_000;
/// 100 % in thousandths.
const WHOLE: u32 = 100_000;

/// Speed, share and consistency, for every reader of results and spots.
#[derive(Debug)]
pub(crate) struct FigureDomainService;

impl FigureDomainService {
    /// Words per minute for letters typed in that time; nothing without time.
    pub(crate) fn speed(letters: u64, time_ms: u64) -> Option<u32> {
        letters
            .saturating_mul(LETTER_PER_MS)
            .checked_div(time_ms)
            .map(narrow)
    }

    /// The percent of a part; nothing without a whole.
    pub(crate) fn share(part: u64, all: u64) -> Option<u32> {
        part.saturating_mul(u64::from(WHOLE))
            .checked_div(all)
            .map(narrow)
    }

    /// 100 % less the standard deviation as a share of the mean; nothing when the mean is 0.
    /// With `n` numbers, their sum `s` and the sum of their squares `q` the share is
    /// `sqrt(n * q - s * s) / s`.
    pub(crate) fn consistency(numbers: SpreadValueObject) -> Option<u32> {
        let whole = u128::from(WHOLE);
        let variance = (numbers.count * numbers.squares).saturating_sub(numbers.sum * numbers.sum);
        let deviation = (variance * whole * whole).isqrt();
        let share = deviation.checked_div(numbers.sum).map(narrow)?;
        Some(WHOLE.saturating_sub(share))
    }
}

fn narrow(number: impl TryInto<u32>) -> u32 {
    number.try_into().unwrap_or(u32::MAX)
}

#[cfg(test)]
#[path = "figure_domain_service_test.rs"]
mod figure_domain_service_test;
