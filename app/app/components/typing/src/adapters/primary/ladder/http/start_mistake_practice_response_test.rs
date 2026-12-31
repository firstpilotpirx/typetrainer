use serde_json::json;

use super::{StartMistakePracticeResponse, TypingTestEntity};
use crate::TestIdValueObject;
use crate::lib_test::{length, start_by_steps};

#[test]
fn the_answer_holds_the_mistakes_and_the_lines() {
    let steps = start_by_steps(&["bnbn nbnb"]).steps.unwrap();
    let id = TestIdValueObject::from_numbers(0, 1);
    let test = TypingTestEntity::by_steps(id, length(300), steps);

    let answer = serde_json::to_value(StartMistakePracticeResponse::from(&test)).unwrap();

    let expected = json!({
        "id": "00000000000000000000000000000001",
        "seconds": 300,
        "spots": [{ "what": "letters", "name": "b" }],
        "lines": [{ "what": "letters", "name": "b", "step": "keys", "words": ["bnbn", "nbnb"] }],
    });
    assert_eq!(answer, expected);
}
