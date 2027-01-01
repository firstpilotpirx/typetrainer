use serde_json::json;

use super::{ProgressPointValueObject, WeakKindResponse, WeakKindValueObject, WeakRowValueObject};
use crate::core::domain::statistics::slot_enum::SlotEnum;
use crate::core::domain::weakprogress::weak_state_enum::WeakStateEnum;

#[test]
fn a_kind_tells_its_counts_its_line_and_its_rows() {
    let kind = WeakKindValueObject {
        weak: 1,
        learned: 2,
        new: 3,
        judged: true,
        points: vec![ProgressPointValueObject {
            from: "2026-06-30".to_owned(),
            slot: SlotEnum::Day,
            figures: 4,
        }],
        count: 5,
        rows: vec![WeakRowValueObject {
            name: "b".to_owned(),
            then: 82_000,
            now: 91_500,
            state: WeakStateEnum::Better,
        }],
    };

    let told = serde_json::to_value(WeakKindResponse::from(kind)).unwrap();

    let expected = json!({
        "weak": 1, "learned": 2, "new": 3, "judged": true, "count": 5,
        "points": [{ "from": "2026-06-30", "slot": "day", "weak": 4 }],
        "rows": [{ "name": "b", "then": 82.0, "now": 91.5, "state": "better" }],
    });
    assert_eq!(told, expected);
}
