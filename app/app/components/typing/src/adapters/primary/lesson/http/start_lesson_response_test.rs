use serde_json::json;

use super::{StartLessonResponse, TypingTestEntity};
use crate::lib_test::start_by_steps;
use crate::{LayoutEnum, LessonMarkValueObject, TestIdValueObject, TestLengthValueObject};

#[test]
fn the_answer_holds_the_lines_and_the_mark() {
    let mut steps = start_by_steps(&["bnbn nbnb"]).steps.unwrap();
    steps.lesson = Some(LessonMarkValueObject {
        capitals: true,
        mix: None,
    });
    steps.layout = Some(LayoutEnum::Colemak);
    let id = TestIdValueObject::from_numbers(0, 1);
    let test = TypingTestEntity::by_steps(id, TestLengthValueObject::of_lesson(), steps);

    let answer = serde_json::to_value(StartLessonResponse::from(&test)).unwrap();

    let expected = json!({
        "id": "00000000000000000000000000000001",
        "seconds": 3_600,
        "spots": [{ "what": "letters", "name": "b" }],
        "lines": [{ "what": "letters", "name": "b", "step": "keys", "words": ["bnbn", "nbnb"] }],
        "layout": "colemak",
        "lesson": { "capitals": true },
    });
    assert_eq!(answer, expected);
}
