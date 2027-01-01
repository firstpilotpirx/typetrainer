use super::{StatisticsEntity, StatisticsValueObject, VocabularyValueObject};
use crate::core::domain::statistics::mod_test::question;
use crate::core::domain::statistics::period_enum::PeriodEnum;
use crate::lib_test::{WHOLE, facts_of, length, presses, start_of_text};
use crate::{JournalRecordEnum, TestStartValueObject, WordListValueObject};

/// The facts of a test with so many right letters.
fn letters(id: u64, day: &str, seconds: u16, count: usize) -> Vec<JournalRecordEnum> {
    let text = "e".repeat(count);
    let start = TestStartValueObject {
        length: length(seconds),
        ..start_of_text(day, &text)
    };
    facts_of(id, &start, presses(&text, &text, 1), WHOLE)
}

fn statistics(
    period: PeriodEnum,
    facts: impl IntoIterator<Item = JournalRecordEnum>,
) -> StatisticsValueObject {
    let list = WordListValueObject::from_entries(["their", "her"]).unwrap();
    let vocabulary = VocabularyValueObject::from_list(&list);
    let mut counted = StatisticsEntity::new(question(period), &vocabulary);
    for fact in facts {
        counted.apply(fact);
    }
    counted.statistics()
}

#[test]
fn a_long_test_weighs_more_than_a_short_one() {
    let facts = [
        letters(1, "2026-06-30", 60, 300),
        letters(2, "2026-06-30", 180, 600),
    ];

    let day = statistics(PeriodEnum::Day, facts.concat());

    assert_eq!(day.tests, 2);
    assert_eq!(day.progress.now.and_then(|now| now.speed), Some(45_000));
    assert_eq!(day.progress.points.len(), 2);
}

#[test]
fn better_than_before() {
    let facts = [
        letters(1, "2026-05-31", 60, 215),
        letters(2, "2026-06-30", 60, 235),
    ];

    let month = statistics(PeriodEnum::Month, facts.concat()).progress;

    assert_eq!(month.before.and_then(|before| before.speed), Some(43_000));
    assert_eq!(month.now.and_then(|now| now.speed), Some(47_000));
}

#[test]
fn the_tables_hold_the_spots_of_the_period_only() {
    let test = |id, day: &str| {
        let text = ["their"; 10].join(" ");
        let start = start_of_text(day, &text);
        facts_of(id, &start, presses(&text, &text, 300), WHOLE)
    };
    let old = statistics(PeriodEnum::Day, test(1, "2026-06-29"));
    let day = statistics(PeriodEnum::Day, test(1, "2026-06-30"));

    assert_eq!(old.letters.count(), 0);
    let names = |table: &super::SpotTableValueObject| -> Vec<String> {
        table.rows().iter().map(|row| row.name.clone()).collect()
    };
    assert_eq!(names(&day.letters), ["e", "h", "i", "r", "t"]);
    assert_eq!(names(&day.words), ["their"]);
    assert_eq!(day.combinations.rows()[0].name, "ei");
    assert_eq!(day.combinations.rows()[0].speed, Some(40_000));
}
