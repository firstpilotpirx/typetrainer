use super::{
    ProgressValueObject, SpotKeyValueObject, SpotStatisticsEntity, StatisticsQuestionValueObject,
    VocabularyValueObject,
};
use crate::core::domain::statistics::period_enum::PeriodEnum;
use crate::core::domain::statistics::statistics_kind_enum::StatisticsKindEnum;
use crate::lib_test::{WHOLE, facts_of, presses, question, start, start_by_steps, start_of_text};
use crate::{PracticeKindEnum, WordListValueObject};

/// The progress of a combination after "their" yesterday and, 200 and 400 milliseconds a letter,
/// today; the second time today with a mistake in "th".
fn progress(period: PeriodEnum, name: &str) -> ProgressValueObject {
    let list = WordListValueObject::from_entries(["their"]).unwrap();
    let vocabulary = VocabularyValueObject::from_list(&list);
    let spot = SpotKeyValueObject::new(PracticeKindEnum::Combinations, name.to_owned());
    let mut counted = SpotStatisticsEntity::new(question(period), &spot, &vocabulary);
    for (id, day, typed, gap_ms) in TESTS {
        let start = start_of_text(day, "their");
        for fact in facts_of(id, &start, presses("their", typed, gap_ms), WHOLE) {
            counted.apply(fact);
        }
    }
    counted.progress()
}

const TESTS: [(u64, &str, &str, u32); 3] = [
    (1, "2026-06-29", "their", 100),
    (2, "2026-06-30", "their", 200),
    (3, "2026-06-30", "txeir", 400),
];

#[test]
fn a_spot_has_its_own_numbers_and_a_point_from_one_sample_on() {
    let th = progress(PeriodEnum::Day, "Th");

    let now = th.now.unwrap();
    assert_eq!((now.speed, now.accuracy), (Some(60_000), 50_000));
    assert_eq!(now.consistency, None);
    assert_eq!(th.before.and_then(|before| before.speed), Some(120_000));
    let accuracies = th.points.iter().map(|point| point.figures.accuracy);
    assert_eq!(accuracies.collect::<Vec<_>>(), [100_000, 0]);
}

#[test]
fn the_consistency_of_a_spot_tells_how_even_its_times_are() {
    let ir = progress(PeriodEnum::Day, "ir").now.unwrap();

    // WHY: 200 and 400 ms: the mean is 300 and the deviation 100.
    assert_eq!((ir.speed, ir.consistency), (Some(40_000), Some(66_667)));
}

#[test]
fn a_spot_can_be_followed_over_tests_and_practice_together() {
    let list = WordListValueObject::from_entries(["their"]).unwrap();
    let vocabulary = VocabularyValueObject::from_list(&list);
    let spot = SpotKeyValueObject::new(PracticeKindEnum::Letters, "b".to_owned());
    let points = |of| {
        let question = StatisticsQuestionValueObject {
            of,
            ..question(PeriodEnum::All)
        };
        let mut counted = SpotStatisticsEntity::new(question, &spot, &vocabulary);
        for (id, start) in [(1, start("b")), (2, start_by_steps(&["b"]))] {
            for fact in facts_of(id, &start, presses("b", "b", 1), WHOLE) {
                counted.apply(fact);
            }
        }
        let all = counted.samples.count();
        (all, counted.progress().now.is_some())
    };

    assert_eq!(points(StatisticsKindEnum::Tests), (1, true));
    assert_eq!(points(StatisticsKindEnum::Both), (2, true));
}

#[test]
fn a_spot_not_typed_has_no_numbers() {
    assert_eq!(
        progress(PeriodEnum::Day, "ab"),
        ProgressValueObject::default()
    );
}
