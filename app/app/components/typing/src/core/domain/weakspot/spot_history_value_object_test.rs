use jiff::civil::Date;

use super::{SamplesValueObject, SpotHistoryValueObject};

const FEWEST: u32 = 5;

/// The history of days of January with so many right and wrong samples.
fn history(days: &[(i8, u32, u32)]) -> SpotHistoryValueObject {
    let january = Date::default();
    let mut history = SpotHistoryValueObject::default();
    for &(day, right, wrong) in days {
        for at in 0..right + wrong {
            history.add(
                january.with().day(day).build().unwrap(),
                SamplesValueObject::one(at < right, []),
            );
        }
    }
    history
}

#[test]
fn the_worse_share_is_that_of_all_or_of_the_last_three_days() {
    let new_mistakes = history(&[(1, 99, 1), (2, 2, 2), (3, 2, 2), (4, 2, 2)]);
    let old_mistakes = history(&[(1, 5, 5), (2, 9, 1), (3, 9, 1), (4, 9, 1)]);

    assert_eq!(new_mistakes.worse(FEWEST).right_share(), 50_000);
    assert_eq!(old_mistakes.worse(FEWEST).right_share(), 80_000);
}

#[test]
fn now_is_the_share_of_the_last_days_when_they_are_enough() {
    let enough = history(&[(1, 5, 5), (2, 9, 1), (3, 9, 1), (4, 9, 1)]);
    let few = history(&[(1, 9, 1), (2, 1, 0), (3, 1, 0), (4, 1, 0)]);

    assert_eq!(enough.now(FEWEST).right_share(), 90_000);
    assert_eq!(few.now(FEWEST).right_share(), 92_307);
}

#[test]
fn a_few_samples_of_the_last_days_say_nothing() {
    let few = history(&[(1, 99, 1), (2, 0, 1), (3, 0, 1), (4, 0, 1)]);

    assert!(!few.is_mistyped(FEWEST));
}

#[test]
fn an_older_day_that_comes_late_is_no_last_day() {
    let late = history(&[(2, 9, 1), (3, 9, 1), (4, 9, 1), (1, 0, 9)]);

    assert_eq!(late.worse(FEWEST).right_share(), 69_230);
    assert!(
        history(&[(2, 99, 0), (3, 1, 0), (4, 1, 0), (1, 0, 99)])
            .worse(FEWEST)
            .mistakes()
            > 0
    );
}

#[test]
fn a_spot_is_learned_from_98_percent_on_the_last_days() {
    let learned = history(&[(1, 5, 5), (2, 98, 2), (3, 1, 0), (4, 1, 0)]);
    let not_yet = history(&[(1, 5, 5), (2, 30, 1), (3, 1, 0), (4, 1, 0)]);

    assert!(!learned.is_mistyped(FEWEST));
    assert!(not_yet.is_mistyped(FEWEST));
}

#[test]
fn a_spot_is_weak_under_95_percent() {
    assert!(!history(&[(1, 95, 5)]).is_mistyped(FEWEST));
    assert!(history(&[(1, 94, 6)]).is_mistyped(FEWEST));
    assert_eq!(history(&[(1, 94, 6)]).all().all(), 100);
}
