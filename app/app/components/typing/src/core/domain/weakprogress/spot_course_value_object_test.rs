use jiff::civil::date;

use super::{SamplesValueObject, SpotCourseValueObject, WeakStateEnum};
use crate::PracticeKindEnum;
use crate::lib_test::spot;

const YEAR: i16 = 2026;
const JUNE: i8 = 6;

/// Types "b" on a day of June, so often right and so often wrong.
fn add(course: &mut SpotCourseValueObject, day: i8, right: u32, wrong: u32) {
    for at in 0..right + wrong {
        course.add(
            date(YEAR, JUNE, day),
            SamplesValueObject::one(at < right, []),
        );
    }
    course.judge();
}

fn course() -> SpotCourseValueObject {
    SpotCourseValueObject::new(spot(PracticeKindEnum::Letters, "b"))
}

/// The shares then and now and the state.
fn row(course: &SpotCourseValueObject, typed_before: bool) -> Option<(u32, u32, WeakStateEnum)> {
    let (_, row) = course.row(typed_before)?;
    Some((row.then, row.now, row.state))
}

#[test]
fn a_spot_weak_only_within_a_day_is_not_shown() {
    let mut b = course();
    b.begin_period();
    add(&mut b, 1, 5, 5);
    assert!(b.is_weak());
    add(&mut b, 1, 490, 0);
    b.end_day();

    assert_eq!(row(&b, true), None);
}

#[test]
fn a_spot_is_new_only_when_something_was_typed_before() {
    let mut b = course();
    b.begin_period();
    add(&mut b, 1, 8, 2);
    b.end_day();

    assert_eq!(row(&b, true), Some((80_000, 80_000, WeakStateEnum::New)));
    assert_eq!(row(&b, false), Some((80_000, 80_000, WeakStateEnum::Same)));
}

#[test]
fn a_spot_with_few_samples_is_not_judged() {
    let mut b = course();
    add(&mut b, 1, 0, 9);

    assert!(!b.is_judged());
    assert!(!b.is_weak());
    add(&mut b, 1, 0, 1);
    assert!(b.is_judged());
}

#[test]
fn a_spot_weak_before_stays_known_by_that_share() {
    let mut b = course();
    add(&mut b, 1, 82, 18);
    b.begin_period();
    add(&mut b, 2, 70, 30);
    b.end_day();

    assert_eq!(row(&b, true), Some((82_000, 76_000, WeakStateEnum::Worse)));
}
