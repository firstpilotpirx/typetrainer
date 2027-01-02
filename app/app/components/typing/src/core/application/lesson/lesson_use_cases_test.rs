use crate::lib_test::use_cases;

use crate::core::domain::lesson::lesson_choice_enum::LessonChoiceEnum;

#[test]
fn a_shown_lesson_can_be_started() {
    let lessons = &use_cases().lessons;
    let course = lessons.show.execute().remove(0);
    let name = course.next().unwrap().name.clone();

    let choice = LessonChoiceEnum::Items(vec![name.clone()]);
    let test = lessons.start.execute(course.kind, choice, false).unwrap();

    assert_eq!(test.steps().unwrap().spots[0].name, name);
}
