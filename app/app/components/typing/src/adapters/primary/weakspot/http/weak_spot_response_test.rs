use serde_json::json;

use super::WeakSpotResponse;
use crate::core::domain::weakspot::samples_value_object::SamplesValueObject;
use crate::lib_test::weak_combination;

#[test]
fn a_spot_without_a_time_tells_none() {
    let told = |samples| {
        let spot = weak_combination("ing", samples);
        serde_json::to_value(WeakSpotResponse::from(&spot)).unwrap()
    };

    assert_eq!(
        told(SamplesValueObject::one(true, [120])),
        json!({
            "name": "ing", "what": "combinations", "group": "3", "right": 100_000, "delay_ms": 120,
        })
    );
    assert_eq!(
        told(SamplesValueObject::one(false, [])),
        json!({ "name": "ing", "what": "combinations", "group": "3", "right": 0 })
    );
}
