use serde_json::json;

use super::{TrainedMistakeResponse, TrainedMistakeValueObject};
use crate::lib_test::spot;
use crate::{LadderStepEnum, PracticeKindEnum};

#[test]
fn a_passed_mistake_is_told_with_both_shares() {
    let trained = TrainedMistakeValueObject {
        spot: spot(PracticeKindEnum::Letters, "b"),
        first_right: 90_000,
        last_right: 97_500,
        step: LadderStepEnum::Mixed,
        passed: true,
    };

    let answer = serde_json::to_value(TrainedMistakeResponse::from(&trained)).unwrap();

    let expected = json!({
        "what": "letters", "name": "b", "first_right": 90_000, "last_right": 97_500,
        "step": "mixed", "passed": true,
    });
    assert_eq!(answer, expected);
}
