use super::{
    Arc, PeriodEnum, ShowStatisticsUseCase, SpotKeyValueObject, StatisticsKindEnum,
    VocabularyValueObject,
};
use crate::lib_test::{WHOLE, facts_of, practice, presses, recorded, spot, start_of_text};
use crate::{PracticeKindEnum, TestStartValueObject, WordListValueObject};

const GAP_MS: u32 = 100;

/// The use case after "their" was typed on two days: today and long ago.
fn show() -> ShowStatisticsUseCase {
    let list = WordListValueObject::from_entries(["their"]).unwrap();
    let days = [(1, "2020-01-31"), (2, "2026-06-30")];
    let facts = days.map(|(id, day)| {
        let keys = presses("their", "their", GAP_MS);
        facts_of(id, &start_of_text(day, "their"), keys, WHOLE)
    });
    ShowStatisticsUseCase::new(
        Arc::new(VocabularyValueObject::from_list(&list)),
        recorded(facts.concat()),
    )
}

#[test]
fn a_period_ends_on_the_day_of_the_calendar() {
    let tests = |period, of| show().execute(period, of, None).unwrap().tests;

    assert_eq!(tests(PeriodEnum::Day, StatisticsKindEnum::Tests), 1);
    assert_eq!(tests(PeriodEnum::All, StatisticsKindEnum::Tests), 2);
    assert_eq!(tests(PeriodEnum::All, StatisticsKindEnum::Practice), 0);
}

#[test]
fn a_table_can_be_cut_to_its_first_rows() {
    let table = |rows| {
        let all = show().execute(PeriodEnum::All, StatisticsKindEnum::Tests, rows);
        let words = all.unwrap().words;
        (words.count(), words.rows().len())
    };

    assert_eq!(table(None), (1, 1));
    assert_eq!(table(Some(0)), (1, 0));
}

#[test]
fn a_combination_of_the_word_list_has_its_progress() {
    let points = |name: &str| {
        let spot = SpotKeyValueObject::new(PracticeKindEnum::Combinations, name.to_owned());
        let progress = show().execute_for_spot(PeriodEnum::All, StatisticsKindEnum::Tests, &spot);
        progress.unwrap().points.len()
    };

    assert_eq!((points("th"), points("xy")), (2, 0));
}

#[test]
fn a_spot_has_points_of_tests_and_of_practice() {
    let list = WordListValueObject::from_entries(["their"]).unwrap();
    let practised = TestStartValueObject {
        practice: Some(practice(PracticeKindEnum::Words, "all", &[])),
        ..start_of_text("2026-06-30", "their")
    };
    let facts = [(1, start_of_text("2026-06-29", "their")), (2, practised)]
        .map(|(id, start)| facts_of(id, &start, presses("their", "xheir", GAP_MS), WHOLE));
    let show = ShowStatisticsUseCase::new(
        Arc::new(VocabularyValueObject::from_list(&list)),
        recorded(facts.concat()),
    );
    let t = spot(PracticeKindEnum::Letters, "t");

    let progress = show.execute_for_spot(PeriodEnum::Week, StatisticsKindEnum::Both, &t);

    assert_eq!(progress.unwrap().points.len(), 2);
}
