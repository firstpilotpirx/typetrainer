use serde_json::json;

use super::LadderSpotResponse;
use crate::PracticeKindEnum;
use crate::lib_test::spot;

#[test]
fn a_mistake_is_told_with_its_kind() {
    let seven = spot(PracticeKindEnum::Numbers, "7");

    let answer = serde_json::to_value(LadderSpotResponse::from(&seven)).unwrap();

    assert_eq!(answer, json!({ "what": "numbers", "name": "7" }));
}
