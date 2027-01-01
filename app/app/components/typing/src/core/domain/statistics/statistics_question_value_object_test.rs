use super::{
    PeriodEnum, PeriodPartEnum, StatisticsKindEnum, StatisticsQuestionValueObject,
    TestStartValueObject,
};
use crate::StartTimeValueObject;
use crate::core::domain::statistics::mod_test::question;
use crate::lib_test::{start, start_of_text};

fn part_of(period: PeriodEnum, day: &str) -> Option<PeriodPartEnum> {
    question(period).part(&start_of_text(day, "their"))
}

#[test]
fn last_7_days() {
    let days = ["2026-06-30", "2026-06-24", "2026-06-23", "2026-06-17"];
    let parts = days.map(|day| part_of(PeriodEnum::Week, day));

    assert_eq!(
        parts,
        [
            Some(PeriodPartEnum::Now),
            Some(PeriodPartEnum::Now),
            Some(PeriodPartEnum::Before),
            Some(PeriodPartEnum::Before),
        ]
    );
    assert_eq!(part_of(PeriodEnum::Week, "2026-06-16"), None);
}

#[test]
fn test_before_midnight() {
    let late = TestStartValueObject {
        started_at: StartTimeValueObject::from_text("2026-06-29T23:59:00+02:00").unwrap(),
        ..start("their")
    };

    assert_eq!(
        question(PeriodEnum::Day).part(&late),
        Some(PeriodPartEnum::Before)
    );
}

#[test]
fn all_time_holds_every_day_and_has_nothing_before() {
    let parts = ["1999-01-01", "2026-07-01"].map(|day| part_of(PeriodEnum::All, day));

    assert_eq!(parts, [Some(PeriodPartEnum::Now); 2]);
    assert_eq!(part_of(PeriodEnum::Day, "2026-07-01"), None);
}

#[test]
fn practice_is_not_counted_with_tests() {
    let practice = StatisticsQuestionValueObject {
        of: StatisticsKindEnum::Practice,
        ..question(PeriodEnum::All)
    };

    assert_eq!(practice.part(&start("their")), None);
}
