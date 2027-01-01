use std::collections::HashMap;

use jiff::civil::{Date, date};

use super::{NumberedSamples, PracticeKindEnum, SamplesValueObject, SpotCoursesValueObject};
use crate::lib_test::spot;

const DAY: Date = date(2026, 6, 1);

/// 10 samples of a spot, all right or all wrong.
fn ten(
    courses: &mut SpotCoursesValueObject,
    kind: PracticeKindEnum,
    name: &str,
    right: bool,
) -> NumberedSamples {
    const TEN: usize = 10;
    let mut samples = SamplesValueObject::default();
    for _ in 0..TEN {
        samples.add(SamplesValueObject::one(right, []));
    }
    courses.numbered(HashMap::from([(spot(kind, name), samples)]))
}

#[test]
fn the_weak_ones_are_counted_for_each_kind() {
    let mut courses = SpotCoursesValueObject::default();
    let b = ten(&mut courses, PracticeKindEnum::Letters, "b", false);
    let th = ten(&mut courses, PracticeKindEnum::Combinations, "th", false);
    courses.add_before(DAY, b);
    courses.begin_period();

    assert_eq!(courses.add(DAY, th.clone()), [1, 1, 0]);
    assert_eq!(courses.add(DAY, th), [1, 1, 0]);
}

#[test]
fn digits_and_symbols_are_left_out() {
    let mut courses = SpotCoursesValueObject::default();

    assert_eq!(ten(&mut courses, PracticeKindEnum::Numbers, "7", false), []);
    assert_eq!(ten(&mut courses, PracticeKindEnum::Symbols, "{", false), []);
}

#[test]
fn a_kind_is_judged_from_one_spot_with_enough_samples_on() {
    let mut courses = SpotCoursesValueObject::default();
    let a = ten(&mut courses, PracticeKindEnum::Letters, "a", true);
    courses.add(DAY, a);

    let judged = |kind| courses.of_kind(kind, Vec::new()).judged;
    assert!(judged(PracticeKindEnum::Letters));
    assert!(!judged(PracticeKindEnum::Words));
}
