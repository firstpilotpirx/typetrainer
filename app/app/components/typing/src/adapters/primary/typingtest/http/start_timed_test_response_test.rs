use serde_json::{Value, json};

use super::StartTimedTestResponse;
use crate::core::domain::practice::practice_choice_value_object::PracticeChoiceValueObject;
use crate::core::domain::practice::practice_kind_enum::PracticeKindEnum;
use crate::lib_test::{MINUTE, practice, test_of};

fn answer(practice: Option<PracticeChoiceValueObject>) -> Value {
    serde_json::to_value(StartTimedTestResponse::from(&test_of(practice))).unwrap()
}

#[test]
fn the_answer_holds_the_test() {
    let expected = json!({
        "id": "00000000000000000000000000000001",
        "seconds": MINUTE,
        "words": ["their"],
    });
    assert_eq!(answer(None), expected);
}

#[test]
fn only_practice_by_mistakes_tells_what_is_trained() {
    let choice = practice(PracticeKindEnum::Letters, "all", &["r", "b"]);

    assert_eq!(answer(Some(choice.clone())).get("trained"), None);
    assert_eq!(
        answer(Some(choice.by_mistakes()))["trained"],
        json!(["r", "b"])
    );
}
