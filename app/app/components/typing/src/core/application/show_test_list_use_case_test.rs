use std::sync::Arc;

use super::{PeriodEnum, ShowTestListUseCase, StatisticsKindEnum};
use crate::lib_test::{Outside, Recorded, WHOLE, facts_of, presses, start_of_text};

/// The use case after "their" was mistyped once today and once long ago.
fn show() -> ShowTestListUseCase {
    let days = [(1, "2020-01-31"), (2, "2026-06-30")];
    let facts = days.map(|(id, day)| {
        let keys = presses("their", "txeir", 100);
        facts_of(id, &start_of_text(day, "their"), keys, WHOLE)
    });
    let journal = Arc::new(Recorded(facts.concat()));
    ShowTestListUseCase::new(journal, Arc::new(Outside::default()))
}

#[test]
fn a_cut_list_keeps_the_numbers_of_all_tests() {
    let list = |period, rows| {
        let list = show().execute(period, StatisticsKindEnum::Tests, rows);
        let list = list.unwrap();
        (list.count, list.rows.len(), list.corrections.mistakes)
    };

    assert_eq!(list(PeriodEnum::All, None), (2, 2, 2));
    assert_eq!(list(PeriodEnum::All, Some(1)), (2, 1, 2));
    assert_eq!(list(PeriodEnum::Day, None), (1, 1, 1));
}

#[test]
fn practice_is_listed_apart() {
    let list = show().execute(PeriodEnum::All, StatisticsKindEnum::Practice, None);

    assert_eq!(list.unwrap().count, 0);
}
