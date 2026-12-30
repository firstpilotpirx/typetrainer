use serde_json::json;

use super::{StatisticsResponse, StatisticsValueObject};
use crate::core::domain::statistics::figures_value_object::FiguresValueObject;
use crate::core::domain::statistics::progress_value_object::ProgressValueObject;

#[test]
fn the_numbers_of_the_period_stand_beside_the_number_of_tests() {
    let statistics = StatisticsValueObject {
        tests: 2,
        progress: ProgressValueObject {
            now: Some(FiguresValueObject {
                speed: Some(45_000),
                accuracy: 94_000,
                consistency: Some(72_000),
            }),
            ..<_>::default()
        },
        ..<_>::default()
    };

    let told = serde_json::to_value(StatisticsResponse::from(statistics)).unwrap();

    let empty = json!({ "count": 0, "rows": [] });
    let expected = json!({
        "tests": 2, "now": { "speed": 45.0, "accuracy": 94.0, "consistency": 72.0 }, "points": [],
        "letters": empty, "combinations": empty, "words": empty,
    });
    assert_eq!(told, expected);
}
