use serde_json::json;

use super::{ProgressPointResponse, ProgressPointValueObject};
use crate::core::domain::statistics::figures_value_object::FiguresValueObject;
use crate::core::domain::statistics::slot_enum::SlotEnum;

#[test]
fn a_point_tells_its_numbers_beside_its_first_day() {
    let point = ProgressPointValueObject {
        from: "2026-06-01".to_owned(),
        slot: SlotEnum::TwoDays,
        figures: FiguresValueObject {
            speed: Some(40_000),
            accuracy: 88_000,
            consistency: None,
        },
    };

    let told = serde_json::to_value(ProgressPointResponse::from(point)).unwrap();

    let expected =
        json!({ "from": "2026-06-01", "slot": "two_days", "speed": 40.0, "accuracy": 88.0 });
    assert_eq!(told, expected);
}
