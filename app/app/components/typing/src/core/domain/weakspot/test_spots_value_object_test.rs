use super::TestSpotsValueObject;

#[test]
fn a_test_without_keys_says_nothing() {
    let nothing = TestSpotsValueObject::default();

    assert!(nothing.spots.is_empty() && nothing.mixed_up.is_empty());
}
