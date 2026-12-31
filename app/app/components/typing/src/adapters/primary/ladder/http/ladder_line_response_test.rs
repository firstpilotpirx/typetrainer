use serde_json::json;

use super::{LadderLineResponse, LadderStepEnum, LadderStepResponse};
use crate::PracticeKindEnum;
use crate::lib_test::{ladder_line, spot};

#[test]
fn a_line_is_told_with_what_it_trains() {
    let ob = spot(PracticeKindEnum::Combinations, "ob");
    let line = ladder_line(&ob, LadderStepEnum::Mixed, "job way");

    let answer = serde_json::to_value(LadderLineResponse::from(&line)).unwrap();

    let expected = json!({
        "what": "combinations", "name": "ob", "step": "mixed", "words": ["job", "way"],
    });
    assert_eq!(answer, expected);
}

#[test]
fn every_step_has_its_name() {
    let names = [
        LadderStepEnum::Keys,
        LadderStepEnum::Combinations,
        LadderStepEnum::Words,
        LadderStepEnum::Mixed,
    ]
    .map(|step| serde_json::to_value(LadderStepResponse::from(step)).unwrap());

    assert_eq!(names, ["keys", "combinations", "words", "mixed"]);
}
