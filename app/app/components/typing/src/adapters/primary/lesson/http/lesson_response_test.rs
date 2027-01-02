use serde_json::{Value, json};

use super::{LessonResponse, LessonStateEnum, LessonValueObject};
use crate::LadderStepEnum;

fn told(state: LessonStateEnum) -> Value {
    let lesson = LessonValueObject {
        state,
        ..LessonValueObject::of_item("b".to_owned())
    };
    serde_json::to_value(LessonResponse::from(&lesson)).unwrap()
}

#[test]
fn every_state_has_its_name_and_only_a_begun_lesson_a_step() {
    let begun = told(LessonStateEnum::Begun(LadderStepEnum::Words));

    let lesson = json!({ "name": "b", "mix": false, "state": "begun", "step": "words" });
    assert_eq!(begun, lesson);
    let others = [
        (LessonStateEnum::New, "new"),
        (LessonStateEnum::Passed, "passed"),
        (LessonStateEnum::Repeat, "repeat"),
    ];
    for (state, name) in others {
        let lesson = json!({ "name": "b", "mix": false, "state": name });
        assert_eq!(told(state), lesson);
    }
}
