use super::{LessonCatalogueDomainService, LessonCourseValueObject, PracticeKindEnum};
use crate::lib_test::{self, KINDS, catalogue};

/// The first combinations of each part in the order of the course.
const FIRST: [&str; 4] = [
    "th he in an er re on at nd ou to en",
    "the and ing ion for you hat ent tha her thi tio",
    "tion that with ther this atio have thin here ment from ould",
    "ation thing other about there tions their ction which would eople peopl",
];

fn courses(words: &[&str]) -> Vec<LessonCourseValueObject> {
    LessonCatalogueDomainService::courses(&catalogue(words))
}

fn course(words: &[&str], kind: PracticeKindEnum) -> LessonCourseValueObject {
    let mut courses = courses(words).into_iter();
    courses.find(|course| course.kind == kind).unwrap()
}

/// Every part with its lessons, the mixes in brackets.
fn shown(course: &LessonCourseValueObject) -> Vec<String> {
    let parts = course.parts.iter().map(|part| {
        let lessons = part.lessons.iter().map(|lesson| {
            if lesson.mix {
                format!("[{}]", lesson.name)
            } else {
                lesson.name.clone()
            }
        });
        let lessons: Vec<String> = lessons.collect();
        format!("{}: {}", part.id, lessons.join(" "))
    });
    parts.collect()
}

fn built_in() -> Vec<LessonCourseValueObject> {
    LessonCatalogueDomainService::courses(&lib_test::built_in())
}

#[test]
fn the_built_in_list_has_a_lesson_for_everything() {
    let courses = built_in();

    let kinds: Vec<_> = courses.iter().map(|course| course.kind).collect();
    let totals: Vec<_> = courses.iter().map(LessonCourseValueObject::total).collect();
    assert_eq!(kinds, KINDS.map(|(_, kind)| kind));
    assert_eq!(totals, [32, 196, 3, 13, 36]);
}

#[test]
fn course_of_letters() {
    assert_eq!(
        shown(&built_in()[0]),
        [
            "home-row: f j d k s a l g h [home-row]",
            "top-row: r u e i w o t y q p [top-row]",
            "bottom-row: v m c n b x z [bottom-row]",
            "together: [left-hand] [right-hand] [all]",
        ]
    );
}

#[test]
fn course_of_combinations() {
    let course = &built_in()[1];

    let parts = course.parts.iter().map(|part| {
        let single = part.lessons.iter().filter(|one| !one.mix).count();
        (part.id.as_str(), single, part.lessons.len())
    });
    let parts: Vec<_> = parts.collect();
    assert_eq!(
        parts,
        [("2", 48, 49), ("3", 48, 49), ("4", 48, 49), ("5", 48, 49)]
    );
    for ((part, first), (size, ..)) in shown(course).iter().zip(FIRST).zip(parts) {
        assert!(part.starts_with(&format!("{size}: {first} ")), "{part}");
        assert!(part.ends_with(&format!(" [{size}]")), "{part}");
    }
}

#[test]
fn courses_of_words_numbers_and_symbols() {
    let courses = built_in();

    assert_eq!(shown(&courses[2]), ["words: [short] [medium] [long]"]);
    assert_eq!(
        shown(&courses[3]),
        ["numbers: 1 2 3 4 5 6 7 8 9 0 [left-hand] [right-hand] [all]"]
    );
    let symbols = shown(&courses[4]);
    assert_eq!(symbols[1], "brackets: ( ) [ ] { } < > [brackets]");
    assert_eq!(symbols[3], "together: [all]");
    assert_eq!(symbols.len(), 4);
}

#[test]
fn a_letter_in_no_word_has_no_lesson() {
    let letters = course(&["rush", "jam"], PracticeKindEnum::Letters);

    assert_eq!(
        shown(&letters),
        [
            "home-row: j s a h [home-row]",
            "top-row: r u [top-row]",
            "bottom-row: m",
            "together: [left-hand] [right-hand] [all]",
        ]
    );
    assert_eq!(letters.mix("left-hand").unwrap().items, ["s", "a", "r"]);
}

#[test]
fn a_list_without_long_words_has_no_lesson_of_them() {
    let list = ["tea", "river"];

    let words = course(&list, PracticeKindEnum::Words);

    assert_eq!(shown(&words), ["words: [short] [medium]"]);
}

#[test]
fn a_part_without_a_lesson_is_left_out() {
    let combinations = course(&["tea"], PracticeKindEnum::Combinations);

    assert_eq!(shown(&combinations), ["2: ea te [2]", "3: tea"]);
}
