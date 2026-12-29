use super::TypingTestEntity;
use crate::core::domain::test_id_value_object::TestIdValueObject;
use crate::core::domain::test_length_enum::TestLengthEnum;
use crate::core::domain::test_words_value_object::TestWordsValueObject;

#[test]
fn a_test_tells_its_id_length_and_words() {
    let id = TestIdValueObject::from_numbers(1, 2);
    let words = TestWordsValueObject::new(vec!["their".to_owned()]);
    let test = TypingTestEntity::new(id.clone(), TestLengthEnum::Long, words.clone());

    assert_eq!(test.id(), &id);
    assert_eq!(test.length(), TestLengthEnum::Long);
    assert_eq!(test.words(), &words);
}
