use super::{
    KeyEventValueObject, TestSpotsDomainService, TestSpotsValueObject, VocabularyValueObject,
};
use crate::core::domain::practice::practice_kind_enum::PracticeKindEnum;
use crate::core::domain::weakspot::spot_key_value_object::SpotKeyValueObject;
use crate::core::domain::word_list_value_object::WordListValueObject;
use crate::lib_test::{presses, start_of_text};

const GAP_MS: u32 = 300;

fn count_keys(text: &str, keys: &[KeyEventValueObject]) -> TestSpotsValueObject {
    let list = WordListValueObject::from_entries(["their", "about", "one", "two"]).unwrap();
    let vocabulary = VocabularyValueObject::from_list(&list);
    TestSpotsDomainService::count(&start_of_text("2026-01-31", text), keys, &vocabulary)
}

fn count(text: &str, typed: &str) -> TestSpotsValueObject {
    count_keys(text, &presses(text, typed, GAP_MS))
}

/// The samples, the share of right ones and the time of a spot.
fn spot(
    spots: &TestSpotsValueObject,
    kind: PracticeKindEnum,
    name: &str,
) -> Option<(u32, u32, Option<u32>)> {
    let key = SpotKeyValueObject::new(kind, name.to_owned());
    let samples = spots.spots.get(&key)?;
    Some((samples.all(), samples.right_share(), samples.time_ms()))
}

#[test]
fn corrected_mistake() {
    let spots = count("r r r r r r r r r r", "x⌫r r r r r r r r r r");

    assert_eq!(
        spot(&spots, PracticeKindEnum::Letters, "r"),
        Some((10, 90_000, None))
    );
    assert_eq!(spots.mixed_up.get(&('r', 'x')), Some(&1));
}

#[test]
fn combination_with_one_wrong_letter() {
    let spots = count("th th th th th", "th th tx th th");

    let share =
        spot(&spots, PracticeKindEnum::Combinations, "th").map(|(all, share, _)| (all, share));
    assert_eq!(share, Some((5, 80_000)));
}

#[test]
fn skipped_letter() {
    let spots = count("their", "teir");

    let letters = ["t", "h", "e", "i", "r"]
        .map(|name| spot(&spots, PracticeKindEnum::Letters, name).map(|(_, share, _)| share));
    assert_eq!(letters, [Some(100_000), Some(0), None, None, None]);
    assert_eq!(spots.mixed_up.len(), 1);
}

#[test]
fn long_pause() {
    let text = "ab ab ab ab ab";
    let mut keys = presses(text, text, GAP_MS);
    for key in &mut keys[7..] {
        key.at_ms += 4_700;
    }

    let spots = count_keys(text, &keys);

    assert_eq!(
        spot(&spots, PracticeKindEnum::Letters, "b"),
        Some((5, 100_000, Some(300)))
    );
}

#[test]
fn a_pause_of_two_seconds_counts() {
    let spots = count_keys("ab", &presses("ab", "ab", 2_000));

    assert_eq!(
        spot(&spots, PracticeKindEnum::Letters, "b"),
        Some((1, 100_000, Some(2_000)))
    );
}

#[test]
fn the_time_of_a_word_is_the_average_of_its_letters_after_the_first() {
    let mut keys = presses("one two", "one two", 100);
    for key in &mut keys[2..] {
        key.at_ms += 200;
    }

    let spots = count_keys("one two", &keys);

    let time = |kind, name| spot(&spots, kind, name).and_then(|(_, _, time)| time);
    assert_eq!(time(PracticeKindEnum::Words, "one"), Some(200));
    assert_eq!(time(PracticeKindEnum::Combinations, "ne"), Some(300));
    assert_eq!(time(PracticeKindEnum::Letters, "o"), Some(100));
    assert_eq!(time(PracticeKindEnum::Letters, "t"), None);
}

#[test]
fn digits_and_symbols_have_a_time_at_every_place() {
    let spots = count("7 {one}", "7 {one}");

    let time = |kind, name| spot(&spots, kind, name).and_then(|(_, _, time)| time);
    assert_eq!(time(PracticeKindEnum::Numbers, "7"), None);
    assert_eq!(time(PracticeKindEnum::Symbols, "{"), Some(300));
    assert_eq!(time(PracticeKindEnum::Symbols, "}"), Some(300));
    assert_eq!(time(PracticeKindEnum::Letters, "o"), None);
}

#[test]
fn a_letter_after_a_mistake_has_no_time() {
    let spots = count("one", "x⌫one");
    let time = |name| spot(&spots, PracticeKindEnum::Letters, name).and_then(|(_, _, time)| time);
    assert_eq!((time("n"), time("e")), (None, Some(300)));
}

#[test]
fn enter_is_mixed_up_but_no_spot() {
    let mut keys = presses("one two", "one two", GAP_MS);
    keys[3].expected = '↵';

    let spots = count_keys("one two", &keys);

    assert_eq!(spots.mixed_up.get(&('↵', ' ')), Some(&1));
    assert!(spots.spots.keys().all(|key| !key.name.contains('↵')));
    assert_eq!(
        spot(&spots, PracticeKindEnum::Words, "one").map(|(_, share, _)| share),
        Some(100_000)
    );
}

#[test]
fn presses_after_the_end_and_words_not_reached_do_not_count() {
    let mut keys = presses("one two", "one", GAP_MS);
    keys[2].at_ms = 60_000;

    let spots = count_keys("one two", &keys);

    assert_eq!(spot(&spots, PracticeKindEnum::Words, "one"), None);
    assert_eq!(spot(&spots, PracticeKindEnum::Letters, "e"), None);
    assert_eq!(spot(&spots, PracticeKindEnum::Letters, "t"), None);
    assert!(spot(&spots, PracticeKindEnum::Letters, "n").is_some());
}
