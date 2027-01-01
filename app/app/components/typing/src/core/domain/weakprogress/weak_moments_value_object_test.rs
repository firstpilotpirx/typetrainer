use std::ops::Range;

use super::{SamplesValueObject, StartTimeValueObject, WeakMomentsValueObject};

/// Where the day of the month and the hour stand in a start time.
const DAY_AND_HOUR: Range<usize> = 8..13;

/// The starts of the moments of each day after three tests, and how many samples each has.
fn days(each_test: bool) -> Vec<Vec<(String, u32)>> {
    let mut moments = WeakMomentsValueObject::new(each_test);
    for start in [
        "2026-06-02T09:00:00Z",
        "2026-06-02T08:00:00Z",
        "2026-06-01T08:00:00Z",
    ] {
        let start = StartTimeValueObject::from_text(start).unwrap();
        moments.add(&start, vec![(0, SamplesValueObject::one(true, []))]);
    }
    let days = moments.days().into_iter();
    days.map(|(_, held)| {
        let held = held.iter();
        held.map(|moment| {
            (
                moment.start.as_str()[DAY_AND_HOUR].to_owned(),
                moment.samples[&0].all(),
            )
        })
        .collect()
    })
    .collect()
}

#[test]
fn the_tests_of_a_day_are_one_moment() {
    let hour = |text: &str, count| (text.to_owned(), count);

    assert_eq!(
        days(false),
        [vec![hour("01T08", 1)], vec![hour("02T09", 2)]]
    );
}

#[test]
fn each_test_is_a_moment_in_the_order_of_time() {
    let hour = |text: &str| (text.to_owned(), 1);

    assert_eq!(
        days(true),
        [vec![hour("01T08")], vec![hour("02T08"), hour("02T09")]]
    );
}
