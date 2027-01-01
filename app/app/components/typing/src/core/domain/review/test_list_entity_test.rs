use super::{TestListEntity, TestListValueObject};
use crate::core::domain::statistics::mod_test::question;
use crate::core::domain::statistics::period_enum::PeriodEnum;
use crate::lib_test::{WHOLE, facts_of, presses, start_of_text};

const TEXT: &str = "their";
const GAP_MS: u32 = 100;

fn list(tests: &[(&str, &str)]) -> TestListValueObject {
    let mut listed = TestListEntity::new(question(PeriodEnum::Week));
    for (id, (day, typed)) in (1..).zip(tests) {
        let start = start_of_text(day, TEXT);
        for fact in facts_of(id, &start, presses(TEXT, typed, GAP_MS), WHOLE) {
            listed.apply(fact);
        }
    }
    listed.list()
}

#[test]
fn the_newest_test_comes_first_whatever_the_order_of_the_journal() {
    let list = list(&[
        ("2026-06-29", TEXT),
        ("2026-06-30", TEXT),
        ("2026-06-25", TEXT),
    ]);

    let started = list.rows.iter().map(|row| row.started_at.day().day());
    assert_eq!(started.collect::<Vec<_>>(), [30, 29, 25]);
}

#[test]
fn only_the_tests_of_the_period_count() {
    let list = list(&[
        ("2026-06-20", "txeir"),
        ("2026-06-29", "txeir"),
        ("2026-06-30", "x⌫their"),
    ]);

    assert_eq!((list.count, list.rows.len()), (2, 2));
    assert_eq!((list.corrections.mistakes, list.corrections.left()), (2, 1));
    assert_eq!(list.corrections.counted_ms, 120_000);
}
