use serde_json::json;

use super::{SlotEnum, SlotResponse};

#[test]
fn every_slot_has_its_name() {
    let slots = [
        SlotEnum::Test,
        SlotEnum::Day,
        SlotEnum::TwoDays,
        SlotEnum::Week,
        SlotEnum::Month,
        SlotEnum::Quarter,
        SlotEnum::Year,
    ];

    let names = serde_json::to_value(slots.map(SlotResponse::from)).unwrap();

    let expected = json!([
        "test", "day", "two_days", "week", "month", "quarter", "year"
    ]);
    assert_eq!(names, expected);
}
