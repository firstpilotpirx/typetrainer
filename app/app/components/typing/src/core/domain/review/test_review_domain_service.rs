//! Reviews one test.

use super::corrections_value_object::CorrectionsValueObject;
use super::mistake_value_object::MistakeValueObject;
use super::reviewed_text_value_object::ReviewedTextValueObject;
use super::slip_value_object::SlipValueObject;
use super::slips_value_object::SlipsValueObject;
use super::test_review_value_object::TestReviewValueObject;
use crate::core::domain::key_event_value_object::KeyEventValueObject;
use crate::core::domain::key_place_value_object::KeyPlaceValueObject;
use crate::core::domain::test_ending_value_object::TestEndingValueObject;
use crate::core::domain::test_start_value_object::TestStartValueObject;
use crate::core::domain::weakspot::test_spots_domain_service::LONGEST_PAUSE_MS;
use crate::core::domain::weakspot::typed_press_enum::TypedPressEnum;

/// The rules of the review.
#[derive(Debug)]
pub(crate) struct TestReviewDomainService;

impl TestReviewDomainService {
    /// The review of what was typed in time.
    pub(crate) fn count(
        start: &TestStartValueObject,
        ending: TestEndingValueObject,
        keys: &[KeyEventValueObject],
    ) -> TestReviewValueObject {
        let presses: Vec<&KeyEventValueObject> = keys
            .iter()
            .filter(|key| key.is_press() && key.at_ms < start.length.milliseconds())
            .collect();
        let words = start.words.words();
        let (text, slips) = read(&presses, words);
        let mistakes: Vec<MistakeValueObject> = slips
            .all()
            .iter()
            .map(|slip| MistakeValueObject {
                word: word_at(words, slip.place).to_owned(),
                at: slip.place.position,
                needed: slip.needed.clone(),
                typed: slip.typed.clone(),
                erased: slip.erased,
                corrected: text.is_right(slip.place),
            })
            .collect();
        let corrected = mistakes.iter().filter(|mistake| mistake.corrected).count();
        TestReviewValueObject {
            text: text.runs(),
            corrections: CorrectionsValueObject {
                mistakes: narrow(mistakes.len()),
                corrected: narrow(corrected),
                erased: slips.erased(),
                time_ms: time_ms(&presses, &text, &slips),
                counted_ms: ending.counted_ms(start.length).into(),
            },
            mistakes,
        }
    }
}

/// The text and the mistakes after these presses.
fn read(
    presses: &[&KeyEventValueObject],
    words: &[String],
) -> (ReviewedTextValueObject, SlipsValueObject) {
    let mut text = ReviewedTextValueObject::default();
    let mut slips = SlipsValueObject::default();
    for (number, (press, did)) in TypedPressEnum::each(presses.iter().copied()).enumerate() {
        match did {
            TypedPressEnum::Named => continue,
            TypedPressEnum::Erased => {
                if text.erase(press.place) {
                    slips.erase(press.place);
                }
                continue;
            }
            TypedPressEnum::Right => {
                slips.end_run();
                slips.close(press.place, number);
            }
            TypedPressEnum::Mistake => {
                slips.end_run();
                slips.begin(SlipValueObject::begin(press, number));
            }
            TypedPressEnum::Following => {
                let row = slips.last().filter(|_| is_letter_of_word(words, press));
                if let Some(slip) = row.filter(|slip| slip.place.word == press.place.word) {
                    slip.collect(press);
                }
            }
        }
        text.fill(press);
    }
    slips.end_run();
    (text, slips)
}

fn word_at(words: &[String], place: KeyPlaceValueObject) -> &str {
    let word = usize::try_from(place.word).ok();
    word.and_then(|word| words.get(word))
        .map_or("", String::as_str)
}

/// Whether the press is inside its word and not on the space after it.
fn is_letter_of_word(words: &[String], press: &KeyEventValueObject) -> bool {
    let letters = word_at(words, press.place).chars().count();
    press.place.position < narrow(letters)
}

/// The pauses in which a mistake was open that is corrected in the end, each once.
fn time_ms(
    presses: &[&KeyEventValueObject],
    text: &ReviewedTextValueObject,
    slips: &SlipsValueObject,
) -> u64 {
    let corrected: Vec<&SlipValueObject> = slips
        .all()
        .iter()
        .filter(|slip| text.is_right(slip.place))
        .collect();
    presses
        .iter()
        .zip(presses.iter().skip(1))
        .enumerate()
        .filter(|(number, _)| corrected.iter().any(|slip| slip.covers(*number)))
        .filter_map(|(_, (press, next))| next.at_ms.checked_sub(press.at_ms))
        .filter(|&pause_ms| pause_ms <= LONGEST_PAUSE_MS)
        .map(u64::from)
        .sum()
}

fn narrow(count: usize) -> u32 {
    u32::try_from(count).unwrap_or(u32::MAX)
}

#[cfg(test)]
#[path = "test_review_domain_service_test.rs"]
mod test_review_domain_service_test;
