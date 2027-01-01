use serde_json::json;

use super::TestRowResponse;
use crate::adapters::primary::review::http::mod_test::test_row;

#[test]
fn a_row_names_its_test() {
    let told = serde_json::to_value(TestRowResponse::from(&test_row())).unwrap();

    let expected = json!({
        "test": "0000000000000000000000000000000a", "started_at": "2026-01-31T08:30:00Z",
        "seconds": 60, "speed": 49.5, "accuracy": 95.0, "mistakes": 6, "left": 1,
    });
    assert_eq!(told, expected);
}
