use serde_json::{Value, json};

use super::{LessonCourseResponse, LessonCourseValueObject, LessonPartValueObject};
use crate::PracticeKindEnum;
use crate::core::domain::lesson::lesson_state_enum::LessonStateEnum;

/// The course of the digit "7" in that state.
fn told(state: LessonStateEnum) -> Value {
    let mut part = LessonPartValueObject::of_items("numbers", vec!["7".to_owned()]);
    part.lessons[0].state = state;
    let course = LessonCourseValueObject {
        kind: PracticeKindEnum::Numbers,
        parts: vec![part],
    };
    serde_json::to_value(LessonCourseResponse::from(&course)).unwrap()
}

#[test]
fn a_course_is_told_with_its_count_and_the_next_lesson() {
    let seven = json!({ "name": "7", "mix": false, "state": "repeat" });
    let expected = json!({
        "what": "numbers", "passed": 1, "total": 1,
        "parts": [{ "id": "numbers", "lessons": [seven] }],
        "next": seven,
    });

    assert_eq!(told(LessonStateEnum::Repeat), expected);
    assert_eq!(told(LessonStateEnum::Passed).get("next"), None);
}
