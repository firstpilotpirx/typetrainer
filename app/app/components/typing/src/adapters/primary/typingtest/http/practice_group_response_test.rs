use serde_json::json;

use super::{PracticeGroupResponse, PracticeGroupValueObject};
use crate::core::domain::practice::practice_kind_enum::PracticeKindEnum;
use crate::core::domain::practice::practice_word_rule_enum::PracticeWordRuleEnum;

#[test]
fn a_group_is_told_with_its_items_and_whether_it_has_words() {
    let group = |list: &[String]| {
        let group = PracticeGroupValueObject::new(
            PracticeKindEnum::Letters,
            "some",
            vec!["r".to_owned(), "b".to_owned()],
            PracticeWordRuleEnum::Holding,
            list,
        );
        serde_json::to_value(PracticeGroupResponse::from(&group)).unwrap()
    };

    assert_eq!(
        group(&["rib".to_owned()]),
        json!({ "id": "some", "items": ["r", "b"], "available": true })
    );
    assert_eq!(group(&[])["available"], json!(false));
}
