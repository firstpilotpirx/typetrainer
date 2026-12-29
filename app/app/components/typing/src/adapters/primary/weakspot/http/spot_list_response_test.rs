use serde_json::json;

use super::{SpotListResponse, SpotListValueObject};

#[test]
fn an_empty_list_tells_why() {
    let told = |judged| {
        let list = SpotListValueObject::from_ranked(judged, []);
        serde_json::to_value(SpotListResponse::from(&list)).unwrap()
    };

    assert_eq!(told(true), json!({ "state": "none", "spots": [] }));
    assert_eq!(told(false), json!({ "state": "too_few", "spots": [] }));
}
