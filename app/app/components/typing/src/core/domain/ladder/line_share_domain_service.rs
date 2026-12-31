//! How well each line was typed.

use std::collections::HashSet;

use super::ladder_line_value_object::LadderLineValueObject;
use crate::core::domain::key_event_value_object::KeyEventValueObject;
use crate::core::domain::key_place_value_object::KeyPlaceValueObject;
use crate::core::domain::test_length_value_object::TestLengthValueObject;
use crate::core::domain::weakspot::samples_value_object::SamplesValueObject;

/// Counts the places of a line that were right at the first try.
#[derive(Debug)]
pub(crate) struct LineShareDomainService;

impl LineShareDomainService {
    /// The share of every line typed to its end in time, in their order. The first press at a
    /// place decides, so what is changed later leaves the share alone. Of wrong letters that follow
    /// each other in a line only the first counts.
    pub(crate) fn count(
        lines: &[LadderLineValueObject],
        keys: &[KeyEventValueObject],
        length: TestLengthValueObject,
    ) -> Vec<SamplesValueObject> {
        let mut typed: Vec<TypedLine> = lines.iter().map(|_| TypedLine::default()).collect();
        let ends = ends_of(lines);
        let mut tried = HashSet::new();
        let mut slip = None;
        for press in presses_in_time(keys, length) {
            if press.typed.is_backspace() {
                slip = None;
            }
            let at = ends.partition_point(|end| end.word < press.place.word);
            let Some(line) = typed.get_mut(at).filter(|_| press.is_letter_press()) else {
                continue;
            };
            let right = press.is_right_press();
            if tried.insert(press.place) && (right || slip != Some(at)) {
                line.share.add(SamplesValueObject::one(right, []));
            }
            line.finished |= ends.get(at) == Some(&press.place);
            slip = (!right).then_some(at);
        }
        let finished = typed.into_iter().take_while(|line| line.finished);
        finished.map(|line| line.share).collect()
    }
}

fn presses_in_time(
    keys: &[KeyEventValueObject],
    length: TestLengthValueObject,
) -> impl Iterator<Item = &KeyEventValueObject> {
    let presses = keys.iter().filter(|key| key.is_press());
    presses.filter(move |key| key.at_ms < length.milliseconds())
}

/// What was typed of one line.
#[derive(Default)]
struct TypedLine {
    share: SamplesValueObject,
    finished: bool,
}

/// The place after the last word of every line.
fn ends_of(lines: &[LadderLineValueObject]) -> Vec<KeyPlaceValueObject> {
    let mut words = 0;
    let end = |line: &LadderLineValueObject| {
        words += line.words.len();
        let letters = line.words.last().map_or(0, |word| word.chars().count());
        Some(KeyPlaceValueObject {
            word: u32::try_from(words.checked_sub(1)?).ok()?,
            position: u32::try_from(letters).ok()?,
        })
    };
    lines.iter().map_while(end).collect()
}

#[cfg(test)]
#[path = "line_share_domain_service_test.rs"]
mod line_share_domain_service_test;
