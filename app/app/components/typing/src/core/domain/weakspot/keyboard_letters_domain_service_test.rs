use jiff::civil::Date;

use super::{
    KeyboardLettersDomainService, PracticeKindEnum, SamplesValueObject, SpotHistoryValueObject,
    SpotKeyValueObject, SpotRowValueObject,
};

/// The time of a letter and its speed: 40 words per minute.
const TIME_MS: u32 = 300;
const SPEED: u32 = 40_000;

fn key(kind: PracticeKindEnum, name: &str) -> SpotKeyValueObject {
    SpotKeyValueObject::new(kind, name.to_owned())
}

fn samples(right: u32, wrong: u32) -> SamplesValueObject {
    let mut sum = SamplesValueObject::default();
    for at in 0..right + wrong {
        sum.add(SamplesValueObject::one(at < right, [TIME_MS]));
    }
    sum
}

/// What was typed on each of the first days of January.
fn history(days: &[(u32, u32)]) -> SpotHistoryValueObject {
    let mut history = SpotHistoryValueObject::default();
    for (&(right, wrong), day) in days.iter().zip(1..) {
        let day = Date::default().with().day(day).build().unwrap();
        history.add(day, samples(right, wrong));
    }
    history
}

fn row(name: &str, right: u32) -> SpotRowValueObject {
    SpotRowValueObject {
        name: name.to_owned(),
        right,
        speed: Some(SPEED),
    }
}

#[test]
fn over_all_tests_a_letter_has_the_share_of_its_weak_spot() {
    let keys = ["r", "q", "e"].map(|name| key(PracticeKindEnum::Letters, name));
    let word = key(PracticeKindEnum::Words, "the");
    let recent = history(&[(990, 10), (15, 2), (14, 3), (14, 2)]);
    let [few, often] = [history(&[(9, 0)]), history(&[(10, 0)])];
    let [r, q, e] = &keys;

    let rows = KeyboardLettersDomainService::of_all_tests(&[
        (r, &recent),
        (q, &few),
        (e, &often),
        (&word, &often),
    ]);

    assert_eq!(rows, [row("e", 100_000), row("r", 86_000)]);
}

#[test]
fn in_one_test_every_typed_letter_counts() {
    let keys = ["z", "a"].map(|name| key(PracticeKindEnum::Letters, name));
    let word = key(PracticeKindEnum::Words, "the");
    let [z, a] = &keys;

    let rows = KeyboardLettersDomainService::of_one_test([
        (z, &samples(1, 1)),
        (a, &samples(1, 0)),
        (&word, &samples(1, 0)),
    ]);

    assert_eq!(rows, [row("a", 100_000), row("z", 50_000)]);
}
