use super::TestReviewValueObject;

#[test]
fn a_test_without_a_key_has_nothing_to_review() {
    let empty = TestReviewValueObject::default();

    assert!(empty.text.is_empty() && empty.mistakes.is_empty());
    assert_eq!(empty.corrections.left(), 0);
}
