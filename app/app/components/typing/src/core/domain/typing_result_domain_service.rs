//! Counts the results of a test. All figures are whole numbers of thousandths.

use super::figure_domain_service::FigureDomainService;
use super::final_text_value_object::FinalTextValueObject;
use super::key_event_value_object::KeyEventValueObject;
use super::speed_point_value_object::SpeedPointValueObject;
use super::spread_value_object::SpreadValueObject;
use super::test_ending_value_object::TestEndingValueObject;
use super::test_length_value_object::TestLengthValueObject;
use super::typing_result_value_object::TypingResultValueObject;

const SECOND_MS: u32 = 1_000;
/// The time one point of the speed during the test covers.
const POINT_MS: u32 = 5_000;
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
            trained: None,
        }
    }
}

fn speed(letters: usize, time_ms: u32) -> u32 {
    FigureDomainService::speed(wide(letters), u64::from(time_ms)).unwrap_or(0)
}

fn wide(count: usize) -> u64 {
    u64::try_from(count).unwrap_or(u64::MAX)
}

fn accuracy(presses: &[&KeyEventValueObject]) -> u32 {
    let all = presses.iter().filter(|key| key.is_letter_press()).count();
    let right = presses.iter().filter(|key| key.is_right_press()).count();
    FigureDomainService::share(wide(right), wide(all)).unwrap_or(0)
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
    FigureDomainService::consistency(SpreadValueObject::of(&counts)).unwrap_or(0)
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
