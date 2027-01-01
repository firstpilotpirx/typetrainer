//! Counts the spots of one test.

use std::ops::Range;

use super::samples_value_object::SamplesValueObject;
use super::spot_stretch_domain_service::SpotStretchDomainService;
use super::test_spots_value_object::TestSpotsValueObject;
use super::typed_place_enum::TypedPlaceEnum;
use super::typed_places_value_object::TypedPlacesValueObject;
use super::vocabulary_value_object::VocabularyValueObject;
use crate::core::domain::key_event_value_object::KeyEventValueObject;
use crate::core::domain::test_start_value_object::TestStartValueObject;

/// A longer pause is no typing time.
pub(crate) const LONGEST_PAUSE_MS: u32 = 2_000;

/// The counting rules of weak spots.
#[derive(Debug)]
pub(crate) struct TestSpotsDomainService;

impl TestSpotsDomainService {
    /// The samples of every spot the user typed in time, and the mixed up letters.
    pub(crate) fn count(
        start: &TestStartValueObject,
        keys: &[KeyEventValueObject],
        vocabulary: &VocabularyValueObject,
    ) -> TestSpotsValueObject {
        let in_time = keys
            .iter()
            .filter(|key| key.is_press() && key.at_ms < start.length.milliseconds());
        let typed = TypedPlacesValueObject::after(in_time);
        let mut test = TestSpotsValueObject::default();
        for &mistake in typed.mistakes() {
            *test.mixed_up.entry(mistake).or_default() += 1;
        }
        let mut before = None;
        for (text, word) in start.words.words().iter().zip(0..).take(typed.words()) {
            let places = places_of(text, word, before, &typed);
            let stretches = SpotStretchDomainService::find(text, vocabulary).into_iter();
            for (key, sample) in
                stretches.filter_map(|(key, stretch)| Some((key, sample(&places, stretch)?)))
            {
                test.spots.entry(key).or_default().add(sample);
            }
            let space = u32::try_from(places.len()).ok();
            before = space.and_then(|position| typed.at(word, position));
        }
        test
    }
}

/// What happened at one place, and its time when it counts.
type Place = (Option<TypedPlaceEnum>, Option<u32>);

/// The places of a word after the place `before` it. The first letter of a row of letters has no
/// time: it holds the reading of the word.
fn places_of(
    text: &str,
    word: u32,
    before: Option<TypedPlaceEnum>,
    typed: &TypedPlacesValueObject,
) -> Vec<Place> {
    let mut before = before;
    let mut in_letters = false;
    text.chars()
        .zip(0..)
        .map(|(letter, position)| {
            let place = typed.at(word, position);
            let is_letter = letter.is_alphabetic();
            let time = (in_letters || !is_letter)
                .then(|| time_between(before, place))
                .flatten();
            before = place;
            in_letters = is_letter;
            (place, time)
        })
        .collect()
}

fn time_between(before: Option<TypedPlaceEnum>, place: Option<TypedPlaceEnum>) -> Option<u32> {
    let from = before?.first_try_ms()?;
    let to = place?.first_try_ms()?;
    to.checked_sub(from)
        .filter(|&time_ms| time_ms <= LONGEST_PAUSE_MS)
}

/// The sample of a stretch: wrong with any mistake in it, none when it is not typed to its end or
/// holds an uncounted wrong letter. Its first letter gives no time, unless it is the only one.
fn sample(places: &[Place], stretch: Range<usize>) -> Option<SamplesValueObject> {
    let held = places.get(stretch)?;
    let mistaken = held
        .iter()
        .any(|(place, _)| *place == Some(TypedPlaceEnum::Mistaken));
    let whole = held
        .iter()
        .all(|(place, _)| place.is_some_and(|place| place != TypedPlaceEnum::Uncounted));
    let after_first = held.get(1..).filter(|rest| !rest.is_empty());
    let times = after_first
        .unwrap_or(held)
        .iter()
        .filter_map(|&(_, time)| time);
    (mistaken || whole).then(|| SamplesValueObject::one(!mistaken, times))
}

#[cfg(test)]
#[path = "test_spots_domain_service_test.rs"]
mod test_spots_domain_service_test;
