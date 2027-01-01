use super::{
    JournalRecordEnum, PeriodEnum, VocabularyValueObject, WeakProgressEntity,
    WeakProgressValueObject,
};
use crate::WordListValueObject;
use crate::core::domain::statistics::mod_test::question_of;
use crate::core::domain::statistics::slot_enum::SlotEnum;
use crate::core::domain::statistics::statistics_kind_enum::StatisticsKindEnum;
use crate::core::domain::weakprogress::weak_kind_value_object::WeakKindValueObject;
use crate::core::domain::weakprogress::weak_state_enum::WeakStateEnum;
use crate::lib_test::{WHOLE, facts_of, presses, start_of_text};

/// A day and what was typed on it: letters, each so often right and so often wrong.
type Typing<'a> = (&'a str, &'a [(&'a str, usize, usize)]);

/// The facts of one test in which a text was typed.
fn test(id: usize, day: &str, text: &str, typed: &str) -> Vec<JournalRecordEnum> {
    let id = u64::try_from(id).unwrap();
    facts_of(
        id,
        &start_of_text(day, text),
        presses(text, typed, 1),
        WHOLE,
    )
}

/// The facts of a test with a row of each letter; every wrong one is followed by a right one.
fn letters((id, &(day, letters)): (usize, &Typing<'_>)) -> Vec<JournalRecordEnum> {
    let rows = |row: &dyn Fn(&str, usize, usize) -> String| {
        let rows = letters
            .iter()
            .map(|&(name, right, wrong)| row(name, right, wrong));
        rows.collect::<Vec<_>>().join(" ")
    };
    let text = rows(&|name, right, wrong| name.repeat(right + wrong));
    let typed =
        rows(&|name, right, wrong| format!("#{name}").repeat(wrong) + &name.repeat(right - wrong));
    test(id, day, &text, &typed)
}

fn progress_of(period: PeriodEnum, facts: Vec<JournalRecordEnum>) -> WeakProgressValueObject {
    let list = WordListValueObject::from_entries(["zebra"]).unwrap();
    let vocabulary = VocabularyValueObject::from_list(&list);
    let question = question_of(period, StatisticsKindEnum::Both);
    let mut counted = WeakProgressEntity::new(question, &vocabulary);
    for fact in facts {
        counted.apply(fact);
    }
    counted.progress()
}

fn weak_letters(period: PeriodEnum, typing: &[Typing<'_>]) -> WeakKindValueObject {
    let facts = typing.iter().enumerate().flat_map(letters).collect();
    progress_of(period, facts).letters
}

fn names(kind: &WeakKindValueObject) -> Vec<&str> {
    kind.rows.iter().map(|row| row.name.as_str()).collect()
}

/// How many are weak, learned and new.
fn counts(kind: &WeakKindValueObject) -> (usize, usize, usize) {
    (kind.weak, kind.learned, kind.new)
}

fn points(kind: &WeakKindValueObject) -> Vec<(&str, usize)> {
    let points = kind.points.iter();
    points
        .map(|point| (point.from.as_str(), point.figures))
        .collect()
}

/// Letters that are right in 80 %.
fn weak(names: &[&'static str]) -> Vec<(&'static str, usize, usize)> {
    const RIGHT: usize = 40;
    const WRONG: usize = 10;
    names.iter().map(|&name| (name, RIGHT, WRONG)).collect()
}

/// Letters without a mistake.
fn right(names: &[&'static str]) -> Vec<(&'static str, usize, usize)> {
    const ENOUGH: usize = 30;
    names.iter().map(|&name| (name, ENOUGH, 0)).collect()
}

const NINE: [&str; 9] = ["a", "b", "c", "d", "e", "f", "g", "h", "i"];

#[test]
fn weak_before_the_period() {
    let month = weak_letters(PeriodEnum::Month, &[("2026-04-30", &weak(&["b"]))]);

    assert_eq!(names(&month), ["b"]);
    assert_eq!(counts(&month), (1, 0, 0));
}

#[test]
fn learned_before_the_period() {
    let learned = right(&["r"]);
    let month = weak_letters(
        PeriodEnum::Month,
        &[
            ("2026-04-30", &weak(&["r"])),
            ("2026-05-17", &learned),
            ("2026-05-18", &learned),
            ("2026-05-19", &learned),
            ("2026-06-10", &learned),
        ],
    );

    assert_eq!(month.rows, []);
    assert!(month.judged);
}

#[test]
fn counts_of_the_month() {
    let learned = right(&NINE[..4]);
    let month = weak_letters(
        PeriodEnum::Month,
        &[
            ("2026-05-15", &weak(&NINE)),
            ("2026-06-10", &learned),
            ("2026-06-11", &learned),
            ("2026-06-12", &learned),
            ("2026-06-20", &weak(&["j"])),
        ],
    );

    assert_eq!(counts(&month), (6, 4, 1));
    assert_eq!((month.count, month.rows.len()), (10, 10));
}

#[test]
fn weak_again() {
    let month = weak_letters(
        PeriodEnum::Month,
        &[
            ("2026-05-15", &weak(&["n"])),
            ("2026-06-05", &right(&["n"])),
            ("2026-06-06", &right(&["n"])),
            ("2026-06-07", &right(&["n"])),
            ("2026-06-20", &weak(&["n"])),
        ],
    );

    assert_eq!(counts(&month), (1, 0, 0));
    let line = points(&month).into_iter().map(|(_, weak)| weak);
    assert_eq!(line.collect::<Vec<_>>(), [1, 0, 1]);
}

#[test]
fn first_month_of_a_new_user() {
    let month = weak_letters(PeriodEnum::Month, &[("2026-06-16", &weak(&NINE[..5]))]);

    assert_eq!(counts(&month), (5, 0, 0));
}

#[test]
fn better_but_weak_and_learned_letter() {
    let then: [(&str, usize, usize); 2] = [("b", 82, 18), ("r", 88, 12)];
    let now: [(&str, usize, usize); 2] = [("b", 91, 9), ("r", 99, 1)];
    let month = weak_letters(
        PeriodEnum::Month,
        &[
            ("2026-05-20", &then),
            ("2026-06-05", &now),
            ("2026-06-06", &now),
            ("2026-06-07", &now),
        ],
    );

    let rows = month.rows.iter();
    assert_eq!(
        rows.map(|row| (row.name.as_str(), row.then, row.now, row.state))
            .collect::<Vec<_>>(),
        [
            ("b", 82_000, 91_000, WeakStateEnum::Better),
            ("r", 88_000, 99_000, WeakStateEnum::Learned),
        ]
    );
}

#[test]
fn not_typed_in_the_period() {
    let text = ["zebra"; 10].join(" ");
    let wrong = text.replace("zebra", "xebra");
    let nearly = text.replacen("zebra", "xebra", 1);
    let days = [
        ("2026-06-01", &wrong),
        ("2026-06-02", &nearly),
        ("2026-06-03", &nearly),
        ("2026-06-04", &nearly),
    ];
    let facts = (0..).zip(days);
    let facts = facts.flat_map(|(id, (day, typed))| test(id, day, &text, typed));

    let week = progress_of(PeriodEnum::Week, facts.collect()).words;

    // WHY: 27 of all 40 are right; of the last 3 days 27 of 30, which is not what made it weak.
    let row = &week.rows[0];
    assert_eq!((row.then, row.now), (67_500, 67_500));
    assert_eq!(
        (row.name.as_str(), row.state),
        ("zebra", WeakStateEnum::Same)
    );
    assert_eq!(week.points, []);
}

#[test]
fn order() {
    let learned: [(&str, usize, usize); 2] = [("r", 100, 0), ("y", 99, 1)];
    let month = weak_letters(
        PeriodEnum::Month,
        &[
            ("2026-05-20", &weak(&["r", "y"])),
            ("2026-06-05", &learned),
            ("2026-06-06", &learned),
            ("2026-06-07", &learned),
            ("2026-06-08", &[("b", 90, 10), ("q", 80, 20), ("c", 90, 10)]),
        ],
    );

    assert_eq!(names(&month), ["q", "b", "c", "y", "r"]);
}

#[test]
fn fewer_from_week_to_week() {
    let learned = right(&NINE[..3]);
    let month = weak_letters(
        PeriodEnum::Month,
        &[
            ("2026-05-15", &weak(&NINE)),
            ("2026-06-01", &right(&["z"])),
            ("2026-06-10", &learned),
            ("2026-06-11", &learned),
            ("2026-06-12", &learned),
        ],
    );

    assert_eq!(
        points(&month),
        [("2026-06-01", 9), ("2026-06-09", 9), ("2026-06-11", 6)]
    );
}

#[test]
fn all_time() {
    let all = weak_letters(
        PeriodEnum::All,
        &[
            ("2024-07-10", &weak(&["a"])),
            ("2024-08-01", &weak(&["b"])),
            ("2025-01-15", &right(&["z"])),
            ("2026-06-01", &weak(&["c"])),
        ],
    );

    assert_eq!(
        points(&all),
        [("2024-07-01", 2), ("2025-01-01", 2), ("2026-04-01", 3)]
    );
    assert!(
        all.points
            .iter()
            .all(|point| point.slot == SlotEnum::Quarter)
    );
    assert_eq!(counts(&all), (3, 0, 0));
}

#[test]
fn a_day_has_a_point_for_each_test_but_shows_only_what_is_weak_at_its_end() {
    let day = weak_letters(
        PeriodEnum::Day,
        &[
            ("2026-06-30", &[("a", 5, 5)]),
            ("2026-06-30", &[("a", 500, 0)]),
        ],
    );

    let line = points(&day).into_iter().map(|(_, weak)| weak);
    assert_eq!(line.collect::<Vec<_>>(), [1, 0]);
    assert_eq!((day.count, day.judged), (0, true));
}

#[test]
fn tests_after_today_and_unfinished_ones_count_nothing() {
    let mut unfinished = letters((1, &("2026-06-30", &weak(&["a"]))));
    unfinished.pop();
    unfinished.extend(letters((2, &("2026-07-01", &weak(&["b"])))));

    let month = progress_of(PeriodEnum::Month, unfinished);

    assert_eq!(month, WeakProgressValueObject::default());
}
