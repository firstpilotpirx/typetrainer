use serde_json::json;

use super::ResultsResponse;
use crate::core::domain::ladder::trained_mistake_value_object::TrainedMistakeValueObject;
use crate::core::domain::speed_point_value_object::SpeedPointValueObject;
use crate::core::domain::typing_result_value_object::TypingResultValueObject;
use crate::lib_test::spot;
use crate::{LadderStepEnum, PracticeKindEnum};

#[test]
fn the_figures_are_told_whole_and_not_in_thousandths() {
    let result = TypingResultValueObject {
        speed: 40_250,
        accuracy: 90_909,
        consistency: 100_000,
        speed_by_time: vec![SpeedPointValueObject {
            second: 5,
            speed: 4_800,
        }],
        trained: None,
    };

    let answer = serde_json::to_value(ResultsResponse::from(&result)).unwrap();

    let expected = json!({
        "speed": 40.25,
        "accuracy": 90.909,
        "consistency": 100.0,
        "speed_by_time": [{ "second": 5, "speed": 4.8 }],
    });
    assert_eq!(answer, expected);
}

#[test]
fn practice_by_steps_tells_how_far_every_mistake_came() {
    let trained = TrainedMistakeValueObject {
        spot: spot(PracticeKindEnum::Combinations, "ob"),
        first_right: 85_000,
        last_right: 92_500,
        step: LadderStepEnum::Words,
        passed: false,
    };

    let result = TypingResultValueObject {
        speed: 0,
        accuracy: 0,
        consistency: 0,
        speed_by_time: Vec::new(),
        trained: Some(vec![trained]),
    };

    let answer = serde_json::to_value(ResultsResponse::from(&result)).unwrap();

    let expected = json!([{
        "what": "combinations", "name": "ob", "first_right": 85_000, "last_right": 92_500,
        "step": "words", "passed": false,
    }]);
    assert_eq!(answer["trained"], expected);
}
