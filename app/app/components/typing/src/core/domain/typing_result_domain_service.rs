//! Counts the results of a test. All figures are whole numbers of thousandths.

use super::final_text_value_object::FinalTextValueObject;
use super::key_event_value_object::KeyEventValueObject;
use super::speed_point_value_object::SpeedPointValueObject;
use super::test_ending_value_object::TestEndingValueObject;
use super::test_length_value_object::TestLengthValueObject;
use super::typing_result_value_object::TypingResultValueObject;

const SECOND_MS: u32 = 1_000;
/// The time one point of the speed during the test covers.
const POINT_MS: u32 = 5_000;
/// One letter in one millisecond, in thousandths of a word of 5 letters per minute.
const LETTER_PER_MS: u64 = 12_000_000;
/// 100 % in thousandths.
const WHOLE: u32 = 100_000;
/// Under so many whole seconds there is no spread to measure.
const SPREAD_SECONDS: usize = 2;

/// The counting rules, for every reader of results.
#[derive(Debug)]
pub(crate) struct TypingResultDomainService;

impl TypingResultDomainService {
    pub(crate) fn count(
        length: TestLengthValueObject,
        ending: TestEndingValueObject,
        keys: &[KeyEventValueObject],
    ) -> TypingResultValueObject {
        let presses: Vec<&KeyEventValueObject> = keys
            .iter()
            .filter(|key| key.is_press() && key.at_ms < length.milliseconds())
            .collect();
        let time_ms = ending.counted_ms(length);
        let text = FinalTextValueObject::after(presses.iter().copied());
        TypingResultValueObject {
            speed: speed(text.right_letters(), time_ms),
            accuracy: accuracy(&presses),
            consistency: consistency(&presses, time_ms),
            speed_by_time: speed_by_time(&presses, time_ms),
        }
    }
}

fn speed(letters: usize, time_ms: u32) -> u32 {
    u64::try_from(letters)
        .unwrap_or(u64::MAX)
        .saturating_mul(LETTER_PER_MS)
        .checked_div(u64::from(time_ms))
        .map_or(0, narrow)
}

fn narrow(number: impl TryInto<u32>) -> u32 {
    number.try_into().unwrap_or(u32::MAX)
}

fn accuracy(presses: &[&KeyEventValueObject]) -> u32 {
    let all = presses.iter().filter(|key| key.is_letter_press()).count();
    let right = presses.iter().filter(|key| key.is_right_press()).count();
    u64::try_from(right)
        .unwrap_or(u64::MAX)
        .saturating_mul(u64::from(WHOLE))
        .checked_div(u64::try_from(all).unwrap_or(u64::MAX))
        .map_or(0, narrow)
}

/// 100 % less the standard deviation of the presses per whole second as a share of their mean.
fn consistency(presses: &[&KeyEventValueObject], time_ms: u32) -> u32 {
    let mut letters = presses
        .iter()
        .filter(|key| key.is_letter_press())
        .peekable();
    if letters.peek().is_none() {
        return 0;
    }
    let seconds = usize::try_from(time_ms / SECOND_MS).unwrap_or(usize::MAX);
    if seconds < SPREAD_SECONDS {
        return WHOLE;
    }
    let mut counts = vec![0_u128; seconds];
    for letter in letters {
        let second = usize::try_from(letter.at_ms / SECOND_MS).unwrap_or(usize::MAX);
        if let Some(count) = counts.get_mut(second) {
            *count += 1;
        }
    }
    WHOLE.saturating_sub(spread(&counts))
}

/// The standard deviation divided by the mean, in thousandths of a percent. With `n` counts,
/// their sum `s` and the sum of their squares `q` it is `sqrt(n * q - s * s) / s`.
fn spread(counts: &[u128]) -> u32 {
    let whole = u128::from(WHOLE);
    let sum: u128 = counts.iter().sum();
    let squares: u128 = counts.iter().map(|count| count * count).sum();
    let size = u128::try_from(counts.len()).unwrap_or(u128::MAX);
    let deviation = ((size * squares - sum * sum) * whole * whole).isqrt();
    deviation.checked_div(sum).map_or(WHOLE, narrow)
}

/// The speed of the right presses in every 5 seconds, then in the rest of a second or more.
fn speed_by_time(presses: &[&KeyEventValueObject], time_ms: u32) -> Vec<SpeedPointValueObject> {
    let mut points = Vec::new();
    let mut from = 0;
    while time_ms - from >= SECOND_MS {
        let to = time_ms.min(from + POINT_MS);
        let right = presses
            .iter()
            .filter(|key| key.is_right_press() && (from..to).contains(&key.at_ms))
            .count();
        points.push(SpeedPointValueObject {
            second: to / SECOND_MS,
            speed: speed(right, to - from),
        });
        from = to;
    }
    points
}

#[cfg(test)]
#[path = "typing_result_domain_service_test.rs"]
mod typing_result_domain_service_test;
