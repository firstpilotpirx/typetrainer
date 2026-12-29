use super::TestStartValueObject;
use crate::core::domain::start_time_value_object::StartTimeValueObject;
use crate::core::domain::test_words_value_object::TestWordsValueObject;
use crate::lib_test::length;

#[test]
fn starts_with_other_words_differ() {
    let start = |word: &str| TestStartValueObject {
        length: length(60),
        started_at: StartTimeValueObject::from_text("2026-01-31T08:30:00Z").unwrap(),
        words: TestWordsValueObject::new(vec![word.to_owned()]),
        practice: None,
    };

    assert_eq!(start("their"), start("their"));
    assert_ne!(start("their"), start("there"));
}
