use super::{
    FiguresValueObject, PeriodPartEnum, PeriodSumsValueObject, ProgressValueObject, SlotEnum,
    StartTimeValueObject,
};
use crate::core::domain::statistics::mod_test::question;
use crate::core::domain::statistics::period_enum::PeriodEnum;

/// The progress of tests at these times; a test counts 1 and a number is how many were counted.
fn progress(period: PeriodEnum, starts: &[&str]) -> ProgressValueObject {
    let mut sums = PeriodSumsValueObject::default();
    for start in starts {
        let start = StartTimeValueObject::from_text(start).unwrap();
        sums.add(PeriodPartEnum::Now, &start, 1);
    }
    sums.progress(question(period), |counts| {
        (!counts.is_empty()).then(|| FiguresValueObject {
            speed: None,
            accuracy: counts.iter().sum(),
            consistency: None,
        })
    })
}

fn points(progress: &ProgressValueObject) -> Vec<(&str, u32)> {
    let points = progress.points.iter();
    points
        .map(|point| (point.from.as_str(), point.figures.accuracy))
        .collect()
}

#[test]
fn day_without_a_test() {
    let week = progress(
        PeriodEnum::Week,
        &["2026-06-24T08:00:00Z", "2026-06-26T08:00:00Z"],
    );

    assert_eq!(points(&week), [("2026-06-24", 1), ("2026-06-26", 1)]);
    assert_eq!(week.points[0].slot, SlotEnum::Day);
}

#[test]
fn all_time_of_a_new_user() {
    let starts = (10..20).map(|day| format!("2026-06-{day}T08:00:00Z"));
    let starts: Vec<String> = starts.collect();

    let all = progress(
        PeriodEnum::All,
        &starts.iter().map(String::as_str).collect::<Vec<_>>(),
    );

    assert_eq!(all.points.len(), 10);
    assert_eq!(points(&all)[9], ("2026-06-19", 1));
    assert_eq!(all.now.map(|figures| figures.accuracy), Some(10));
}

#[test]
fn a_month_has_a_point_for_two_days_from_its_first_day_on() {
    let month = progress(
        PeriodEnum::Month,
        &[
            "2026-06-30T08:00:00Z",
            "2026-06-01T08:00:00Z",
            "2026-06-02T08:00:00Z",
            "2026-06-03T08:00:00Z",
        ],
    );

    assert_eq!(
        points(&month),
        [("2026-06-01", 2), ("2026-06-03", 1), ("2026-06-29", 1)]
    );
}

#[test]
fn a_day_has_a_point_for_each_test_in_the_order_typed() {
    let day = progress(
        PeriodEnum::Day,
        &[
            "2026-06-30T09:00:00+02:00",
            "2026-06-30T08:00:00+01:00",
            "2026-06-30T07:59:00+02:00",
        ],
    );

    assert_eq!(
        points(&day),
        [
            ("2026-06-30T07:59:00+02:00", 1),
            ("2026-06-30T09:00:00+02:00", 1),
            ("2026-06-30T08:00:00+01:00", 1),
        ]
    );
}

#[test]
fn a_point_can_hold_the_last_sum_of_its_days() {
    let mut sums = PeriodSumsValueObject::default();
    for (start, number) in [
        ("2026-06-02T09:00:00Z", 2),
        ("2026-06-02T08:00:00Z", 1),
        ("2026-06-03T08:00:00Z", 3),
    ] {
        let start = StartTimeValueObject::from_text(start).unwrap();
        sums.add(PeriodPartEnum::Now, &start, number);
    }

    let points = sums.points(question(PeriodEnum::Month), |held| held.last().copied());

    let last: Vec<u32> = points.iter().map(|point| point.figures).collect();
    assert_eq!(last, [2, 3]);
}

#[test]
fn tests_before_the_period_are_no_points() {
    let mut sums = PeriodSumsValueObject::default();
    let start = StartTimeValueObject::from_text("2026-06-29T08:00:00Z").unwrap();
    sums.add(PeriodPartEnum::Before, &start, 1);

    assert_eq!(sums.count(), 0);
    assert_eq!(sums.before, [1]);
}
