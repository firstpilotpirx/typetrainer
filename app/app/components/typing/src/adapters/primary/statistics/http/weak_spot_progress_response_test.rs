use serde_json::json;

use super::{ProgressPointValueObject, ProgressValueObject, WeakSpotProgressResponse};
use crate::core::domain::statistics::figures_value_object::FiguresValueObject;
use crate::core::domain::statistics::slot_enum::SlotEnum;

#[test]
fn a_point_tells_only_the_share_of_right_ones() {
    let point = ProgressPointValueObject {
        from: "2026-06-29".to_owned(),
        slot: SlotEnum::TwoDays,
        figures: FiguresValueObject {
            speed: Some(40_000),
            accuracy: 87_500,
            consistency: None,
        },
    };
    let progress = ProgressValueObject {
        points: vec![point],
        ..<_>::default()
    };

    let told = serde_json::to_value(WeakSpotProgressResponse::from(progress)).unwrap();

    let point = json!({ "from": "2026-06-29", "slot": "two_days", "right": 87.5 });
    assert_eq!(told, json!({ "points": [point] }));
}
