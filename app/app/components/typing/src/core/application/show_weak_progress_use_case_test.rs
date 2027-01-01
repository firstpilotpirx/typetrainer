use std::sync::Arc;

use super::{PeriodEnum, ShowWeakProgressUseCase};
use crate::lib_test::{Outside, Recorded, WHOLE, facts_of, practice, presses, spot, start_of_text};
use crate::{PracticeKindEnum, TestStartValueObject, WordListValueObject};

const TEXT: &str = "their their their their their their their their their their";

/// The use case after "their" was mistyped in a test and in practice.
fn show() -> ShowWeakProgressUseCase {
    let list = WordListValueObject::from_entries(["their"]).unwrap();
    let start = start_of_text("2026-06-29", TEXT);
    let practised = TestStartValueObject {
        practice: Some(practice(PracticeKindEnum::Words, "all", &[])),
        ..start_of_text("2026-06-30", TEXT)
    };
    let typed = TEXT.replace("their", "xheir");
    let facts = [(1, start), (2, practised)]
        .map(|(id, start)| facts_of(id, &start, presses(TEXT, &typed, 1), WHOLE));
    let journal = Arc::new(Recorded(facts.concat()));
    ShowWeakProgressUseCase::new(&list, journal, Arc::new(Outside::default()))
}

#[test]
fn a_kind_can_be_cut_to_its_first_rows() {
    let combinations = |rows| {
        let weak = show().execute(PeriodEnum::Week, rows).unwrap();
        (weak.combinations.count, weak.combinations.rows.len())
    };

    assert_eq!(combinations(None), (4, 4));
    assert_eq!(combinations(Some(1)), (4, 1));
}

#[test]
fn a_spot_has_points_of_tests_and_of_practice() {
    let t = spot(PracticeKindEnum::Letters, "t");

    let progress = show().execute_for_spot(PeriodEnum::Week, &t).unwrap();

    assert_eq!(progress.points.len(), 2);
}
