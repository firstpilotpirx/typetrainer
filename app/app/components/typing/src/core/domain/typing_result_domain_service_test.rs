use super::TypingResultDomainService;
use crate::core::domain::key_event_value_object::KeyEventValueObject;
use crate::core::domain::key_kind_enum::KeyKindEnum;
use crate::core::domain::key_place_value_object::KeyPlaceValueObject;
use crate::core::domain::test_end_enum::TestEndEnum;
use crate::core::domain::test_ending_value_object::TestEndingValueObject;
use crate::core::domain::test_length_enum::TestLengthEnum;
use crate::core::domain::typed_key_value_object::TypedKeyValueObject;
use crate::core::domain::typing_result_value_object::TypingResultValueObject;

const RIGHT: &str = "a";
const WRONG: &str = "b";

/// A press at a place of the text "aaa…".
fn press(at_ms: u32, typed: &str, position: u32) -> KeyEventValueObject {
    KeyEventValueObject {
        seq: 0,
        kind: KeyKindEnum::Press,
        at_ms,
        expected: 'a',
        typed: TypedKeyValueObject::from_text(typed).unwrap(),
        place: KeyPlaceValueObject { word: 0, position },
        correction: false,
    }
}

fn row(presses: impl IntoIterator<Item = (u32, &'static str)>) -> Vec<KeyEventValueObject> {
    (0..)
        .zip(presses)
        .map(|(position, (at_ms, typed))| press(at_ms, typed, position))
        .collect()
}

fn whole(keys: &[KeyEventValueObject]) -> TypingResultValueObject {
    let ending = TestEndingValueObject {
        ended: TestEndEnum::Time,
        elapsed_ms: 60_000,
    };
    TypingResultDomainService::count(TestLengthEnum::Short, ending, keys)
}

fn stopped(elapsed_ms: u32, keys: &[KeyEventValueObject]) -> TypingResultValueObject {
    let ending = TestEndingValueObject {
        ended: TestEndEnum::Stopped,
        elapsed_ms,
    };
    TypingResultDomainService::count(TestLengthEnum::Short, ending, keys)
}

#[test]
fn speed_is_the_right_letters_of_the_final_text() {
    let letters = (0..205).map(|n| (n * 100, if n < 5 { WRONG } else { RIGHT }));

    assert_eq!(whole(&row(letters)).speed, 40_000);
}

#[test]
fn speed_of_a_stopped_test_covers_the_time_typed() {
    let keys = row((0..50).map(|n| (n * 100, RIGHT)));

    assert_eq!(stopped(15_000, &keys).speed, 40_000);
    assert_eq!(stopped(0, &keys).speed, 0);
}

#[test]
fn a_corrected_mistake_counts_against_accuracy() {
    let mut keys = row((0..10).map(|n| (n * 100, if n == 9 { WRONG } else { RIGHT })));
    keys.push(press(1_000, "Backspace", 9));
    keys.push(press(1_100, RIGHT, 9));

    let result = whole(&keys);

    assert_eq!(result.accuracy, 90_909);
    assert_eq!(result.speed, 2_000);
}

#[test]
fn an_even_speed_is_fully_consistent() {
    let keys = row((0..120).map(|n| (n * 500, RIGHT)));

    assert_eq!(whole(&keys).consistency, 100_000);
}

#[test]
fn consistency_falls_as_the_seconds_spread() {
    // WHY: 3 and 1 presses: mean 2, deviation 1; then 4 and 0: mean 2, deviation 2.
    let uneven = row([(0, RIGHT), (300, RIGHT), (600, WRONG), (1_500, RIGHT)]);
    let one_second = row([(0, RIGHT), (300, RIGHT), (600, RIGHT), (900, RIGHT)]);
    let one_of_three = row([(0, RIGHT)]);

    assert_eq!(stopped(2_000, &uneven).consistency, 50_000);
    assert_eq!(stopped(2_900, &uneven).consistency, 50_000);
    assert_eq!(stopped(2_000, &one_second).consistency, 0);
    assert_eq!(stopped(3_000, &one_of_three).consistency, 0);
}

#[test]
fn a_test_under_two_seconds_is_consistent_when_a_letter_was_typed() {
    assert_eq!(stopped(1_900, &row([(0, RIGHT)])).consistency, 100_000);
    assert_eq!(stopped(1_900, &[press(0, "Shift", 0)]).consistency, 0);
}

#[test]
fn a_test_without_a_letter_has_no_accuracy() {
    let result = whole(&[press(0, "Shift", 0)]);

    assert_eq!(
        (result.speed, result.accuracy, result.consistency),
        (0, 0, 0)
    );
}

#[test]
fn presses_after_the_end_and_releases_do_not_count() {
    let mut keys = row([(0, RIGHT), (60_000, WRONG), (60_001, RIGHT)]);
    keys.push(KeyEventValueObject {
        kind: KeyKindEnum::Release,
        ..press(10, WRONG, 0)
    });

    let result = whole(&keys);

    assert_eq!(result.accuracy, 100_000);
    assert_eq!(result.speed, 200);
}

#[test]
fn the_speed_during_the_test_has_a_point_every_five_seconds() {
    let keys = row([(0, RIGHT), (4_999, RIGHT), (5_000, RIGHT), (6_000, WRONG)]);
    let points = |elapsed_ms| -> Vec<(u32, u32)> {
        let result = stopped(elapsed_ms, &keys);
        let points = result.speed_by_time.iter();
        points.map(|point| (point.second, point.speed)).collect()
    };

    assert_eq!(points(10_000), [(5, 4_800), (10, 2_400)]);
    assert_eq!(points(7_500), [(5, 4_800), (7, 4_800)]);
    assert_eq!(points(5_900), [(5, 4_800)]);
    assert_eq!(points(900), []);
    assert_eq!(whole(&keys).speed_by_time.len(), 12);
}
