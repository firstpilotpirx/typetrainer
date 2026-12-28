use serde_json::json;

use super::ResultsResponse;
use crate::core::domain::speed_point_value_object::SpeedPointValueObject;
use crate::core::domain::typing_result_value_object::TypingResultValueObject;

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
