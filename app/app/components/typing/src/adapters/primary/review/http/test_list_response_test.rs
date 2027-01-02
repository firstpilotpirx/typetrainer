use serde_json::json;

use super::{TestListResponse, TestListValueObject};
use crate::adapters::primary::review::http::mod_test::test_row;

#[test]
fn a_cut_list_tells_how_many_tests_there_are() {
    let list = TestListValueObject {
        count: 250,
        rows: vec![test_row()],
        ..<_>::default()
    };

    let told = serde_json::to_value(TestListResponse::from(list)).unwrap();

    assert_eq!(told["count"], json!(250));
    assert_eq!(
        told["rows"][0]["test"],
        json!("0000000000000000000000000000000a")
    );
}
