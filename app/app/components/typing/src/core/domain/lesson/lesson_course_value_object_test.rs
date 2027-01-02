use super::{LessonCourseValueObject, LessonPartValueObject, LessonStateEnum, PracticeKindEnum};

const PASSED: LessonStateEnum = LessonStateEnum::Passed;
const REPEAT: LessonStateEnum = LessonStateEnum::Repeat;
const NEW: LessonStateEnum = LessonStateEnum::New;

const LESSONS: usize = 3;

/// The letters "f" and "j" and their mix in these states.
fn course(states: [LessonStateEnum; LESSONS]) -> LessonCourseValueObject {
    let items = vec!["f".to_owned(), "j".to_owned()];
    let mut part = LessonPartValueObject::with_mix("home-row", items);
    for (lesson, state) in part.lessons.iter_mut().zip(states) {
        lesson.state = state;
    }
    LessonCourseValueObject {
        kind: PracticeKindEnum::Letters,
        parts: vec![part],
    }
}

fn next(states: [LessonStateEnum; LESSONS]) -> Option<String> {
    course(states).next().map(|lesson| lesson.name.clone())
}

#[test]
fn passed_lessons_of_a_course() {
    let two = course([PASSED, REPEAT, NEW]);

    assert_eq!((two.passed(), two.total()), (2, 3));
}

#[test]
fn the_first_lesson_that_is_not_passed_is_offered() {
    assert_eq!(next([PASSED, NEW, NEW]).as_deref(), Some("j"));
    assert_eq!(next([REPEAT, PASSED, NEW]).as_deref(), Some("home-row"));
}

#[test]
fn when_all_are_passed_the_first_one_to_repeat_is_offered() {
    assert_eq!(next([PASSED, REPEAT, PASSED]).as_deref(), Some("j"));
    assert_eq!(next([PASSED; 3]), None);
}

#[test]
fn a_mix_is_found_by_its_group() {
    let course = course([NEW; 3]);

    assert_eq!(course.mix("home-row").unwrap().items, ["f", "j"]);
    assert_eq!(course.mix("f"), None);
}
