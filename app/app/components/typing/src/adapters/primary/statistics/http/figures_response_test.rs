use serde_json::json;

use super::{FiguresResponse, FiguresValueObject};

#[test]
fn a_spot_without_a_time_tells_only_its_accuracy() {
    let told = |speed, consistency| {
        let figures = FiguresValueObject {
            speed,
            accuracy: 88_500,
            consistency,
        };
        serde_json::to_value(FiguresResponse::from(figures)).unwrap()
    };

    assert_eq!(
        told(Some(40_000), Some(72_000)),
        json!({ "speed": 40.0, "accuracy": 88.5, "consistency": 72.0 })
    );
    assert_eq!(told(None, None), json!({ "accuracy": 88.5 }));
}
