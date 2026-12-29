use serde_json::json;

use super::{GroupMistakesResponse, SpotListResponse};
use crate::core::domain::weakspot::spot_list_value_object::SpotListValueObject;

#[test]
fn a_group_is_told_with_its_mistakes() {
    let group = GroupMistakesResponse {
        id: "home-row".to_owned(),
        mistakes: SpotListResponse::from(&SpotListValueObject::from_ranked(true, [])),
    };

    assert_eq!(
        serde_json::to_value(group).unwrap(),
        json!({ "id": "home-row", "mistakes": { "state": "none", "spots": [] } })
    );
}
