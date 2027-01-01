use serde_json::json;

use super::{CorrectionsResponse, CorrectionsValueObject};

#[test]
fn the_time_is_told_in_seconds_and_as_a_share() {
    let corrections = CorrectionsValueObject {
        mistakes: 6,
        corrected: 5,
        erased: 8,
        time_ms: 4_200,
        counted_ms: 60_000,
    };

    let told = serde_json::to_value(CorrectionsResponse::from(corrections)).unwrap();

    let expected = json!({
        "mistakes": 6, "corrected": 5, "left": 1, "erased": 8, "seconds": 4.2, "share": 7.0,
    });
    assert_eq!(told, expected);
}
