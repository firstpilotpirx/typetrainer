use super::TypingTestEntity;
use crate::core::domain::test_id_value_object::TestIdValueObject;
use crate::core::domain::test_words_value_object::TestWordsValueObject;
use crate::lib_test::length;

#[test]
fn a_test_tells_its_id_length_and_words() {
    let id = TestIdValueObject::from_numbers(1, 2);
    let words = TestWordsValueObject::new(vec!["their".to_owned()]);
    let test = TypingTestEntity::new(id.clone(), length(120), words.clone());

    assert_eq!(test.id(), &id);
    assert_eq!(test.length(), length(120));
    assert_eq!(test.words(), &words);
}
