use serde_json::json;

use super::{TestListResponse, TestListValueObject, TestRowValueObject};
use crate::TestIdValueObject;
use crate::lib_test::start;

#[test]
fn a_row_names_its_test() {
    let row = TestRowValueObject {
        test: TestIdValueObject::from_numbers(0, 10),
        started_at: start("their").started_at,
        seconds: 60,
        speed: 49_500,
        accuracy: 95_000,
        mistakes: 6,
        left: 1,
    };
    let list = TestListValueObject {
        count: 250,
        rows: vec![row],
        ..<_>::default()
    };

    let told = serde_json::to_value(TestListResponse::from(list)).unwrap();

    assert_eq!(told["count"], json!(250));
    let expected = json!([{
        "test": "0000000000000000000000000000000a", "started_at": "2026-01-31T08:30:00Z",
        "seconds": 60, "speed": 49.5, "accuracy": 95.0, "mistakes": 6, "left": 1,
    }]);
    assert_eq!(told["rows"], expected);
}
