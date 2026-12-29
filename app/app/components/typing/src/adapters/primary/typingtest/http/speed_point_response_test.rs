use serde_json::json;

use super::SpeedPointResponse;
use crate::core::domain::speed_point_value_object::SpeedPointValueObject;

#[test]
fn a_point_is_told_in_words_per_minute() {
    let point = SpeedPointValueObject {
        second: 5,
        speed: 40_500,
    };

    let answer = serde_json::to_value(SpeedPointResponse::from(&point)).unwrap();

    assert_eq!(answer, json!({ "second": 5, "speed": 40.5 }));
}
