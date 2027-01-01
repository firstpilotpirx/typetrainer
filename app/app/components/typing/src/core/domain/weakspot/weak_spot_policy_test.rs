use jiff::civil::Date;

use super::{
    SamplesValueObject, SpotHistoryValueObject, SpotKeyValueObject, SpotListValueObject,
    WeakSpotPolicy,
};
use crate::core::domain::practice::practice_kind_enum::PracticeKindEnum;
use crate::core::domain::weakspot::spot_list_state_enum::SpotListStateEnum;
use crate::lib_test::spot_names as names;

/// A letter with its right and wrong samples and the time of each.
type Letter = (&'static str, u32, u32, u32);

fn key(name: &str) -> SpotKeyValueObject {
    SpotKeyValueObject::new(PracticeKindEnum::Letters, name.to_owned())
}

fn samples((_, right, wrong, time_ms): Letter) -> SamplesValueObject {
    let mut sum = SamplesValueObject::default();
    for at in 0..right + wrong {
        sum.add(SamplesValueObject::one(at < right, [time_ms]));
    }
    sum
}

fn lists(letters: &[Letter]) -> [SpotListValueObject; 2] {
    let known: Vec<(SpotKeyValueObject, SpotHistoryValueObject)> = letters
        .iter()
        .map(|&letter| {
            let mut history = SpotHistoryValueObject::default();
            history.add(Date::default(), samples(letter));
            (key(letter.0), history)
        })
        .collect();
    let spots: Vec<_> = known.iter().map(|(key, history)| (key, history)).collect();
    [
        WeakSpotPolicy::mistyped(&spots),
        WeakSpotPolicy::weak(&spots),
    ]
}

#[test]
fn mistakes_come_before_slowness() {
    let [mistyped, weak] = lists(&[
        ("a", 20, 0, 100),
        ("b", 18, 2, 100),
        ("c", 20, 0, 100),
        ("p", 20, 0, 300),
        ("r", 16, 4, 100),
    ]);

    assert_eq!(names(&mistyped), ["r", "b"]);
    assert_eq!(names(&weak), ["r", "b", "p"]);
    assert_eq!(weak.spots()[2].right(), 100_000);
}

#[test]
fn a_letter_is_slow_from_one_and_a_half_times_the_average_on() {
    let slow = |time_ms| {
        let [_, weak] = lists(&[("a", 10, 0, 100), ("b", 10, 0, 100), ("p", 10, 0, time_ms)]);
        names(&weak).len()
    };

    // WHY: the average holds the slow letter too: (100 + 100 + 200) / 3 * 1.5 = 200.
    assert_eq!((slow(199), slow(200)), (0, 1));
}

#[test]
fn the_slowest_comes_first_and_the_alphabet_decides_between_equals() {
    let [_, weak] = lists(&[
        ("a", 10, 0, 10),
        ("b", 10, 0, 10),
        ("c", 10, 0, 10),
        ("d", 10, 0, 10),
        ("z", 10, 0, 100),
        ("y", 10, 0, 100),
        ("x", 10, 0, 120),
    ]);

    assert_eq!(names(&weak), ["x", "y", "z"]);
}

#[test]
fn a_letter_with_few_samples_is_not_judged() {
    let [mistyped, weak] = lists(&[("a", 0, 9, 900)]);

    assert_eq!(mistyped.state(), SpotListStateEnum::TooFew);
    assert_eq!(weak.state(), SpotListStateEnum::TooFew);
    let mut few = SpotHistoryValueObject::default();
    few.add(Date::default(), samples(("a", 0, 9, 900)));
    assert!(!WeakSpotPolicy::is_mistyped(&key("a"), &few));
    let [mistyped, _] = lists(&[("a", 10, 0, 100)]);
    assert_eq!(mistyped.state(), SpotListStateEnum::NoSpot);
}

#[test]
fn one_test_lists_what_was_mistyped_the_most_mistakes_first() {
    let letters: [Letter; 4] = [
        ("a", 9, 0, 100),
        ("b", 0, 1, 100),
        ("c", 9, 3, 100),
        ("d", 4, 1, 100),
    ];
    let keys = letters.map(|letter| key(letter.0));
    let spots = keys.iter().zip(letters.map(samples)).collect();

    let list = WeakSpotPolicy::of_one_test(spots);

    assert_eq!(names(&list), ["c", "b", "d"]);
    let nothing = WeakSpotPolicy::of_one_test(Vec::new());
    assert_eq!(nothing.state(), SpotListStateEnum::NoSpot);
}
