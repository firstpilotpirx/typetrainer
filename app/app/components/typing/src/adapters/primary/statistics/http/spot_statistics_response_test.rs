use serde_json::json;

use super::{ProgressValueObject, SpotStatisticsResponse};
use crate::core::domain::statistics::figures_value_object::FiguresValueObject;

#[test]
fn a_period_nothing_was_typed_in_is_left_out() {
    let told = |progress: ProgressValueObject| {
        serde_json::to_value(SpotStatisticsResponse::from(progress)).unwrap()
    };
    let before = Some(FiguresValueObject {
        speed: None,
        accuracy: 50_000,
        consistency: None,
    });

    assert_eq!(told(<_>::default()), json!({ "points": [] }));
    assert_eq!(
        told(ProgressValueObject {
            before,
            ..<_>::default()
        }),
        json!({ "before": { "accuracy": 50.0 }, "points": [] })
    );
}
