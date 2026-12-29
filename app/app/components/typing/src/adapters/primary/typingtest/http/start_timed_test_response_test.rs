use super::StartTimedTestResponse;
use crate::core::domain::test_id_value_object::TestIdValueObject;
use crate::core::domain::test_words_value_object::TestWordsValueObject;
use crate::core::domain::typing_test_entity::TypingTestEntity;
use crate::lib_test::length;

#[test]
fn the_answer_holds_the_test() {
    let id = TestIdValueObject::from_numbers(0, 1);
    let words = TestWordsValueObject::new(vec!["their".to_owned()]);
    let test = TypingTestEntity::new(id, length(60), words, None);

    let answer = serde_json::to_value(StartTimedTestResponse::from(&test)).unwrap();

    let expected = serde_json::json!({
        "id": "00000000000000000000000000000001",
        "seconds": 60,
        "words": ["their"],
    });
    assert_eq!(answer, expected);
}
