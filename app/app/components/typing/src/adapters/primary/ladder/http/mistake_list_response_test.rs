use serde_json::json;

use super::MistakeListResponse;
use crate::PracticeKindEnum;
use crate::core::domain::ladder::ladder_pick_policy::LadderPickPolicy;
use crate::core::domain::ladder::ladder_wish_enum::LadderWishEnum;
use crate::lib_test::with_a_weak_r;

#[test]
fn a_mistake_is_told_with_its_share() {
    let letters = LadderWishEnum::Kind(PracticeKindEnum::Letters);
    let list = LadderPickPolicy::pick(with_a_weak_r().spots(), letters);

    let answer = serde_json::to_value(MistakeListResponse::from(list)).unwrap();

    let expected = json!({
        "state": "found",
        "mistakes": [{ "what": "letters", "name": "r", "right": 90_909 }],
    });
    assert_eq!(answer, expected);
}
