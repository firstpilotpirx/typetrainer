use super::TestLengthEnum;

#[test]
fn only_60_and_120_seconds_are_lengths() {
    assert_eq!(
        TestLengthEnum::from_seconds(60),
        Some(TestLengthEnum::Short)
    );
    assert_eq!(
        TestLengthEnum::from_seconds(120),
        Some(TestLengthEnum::Long)
    );
    assert_eq!(TestLengthEnum::from_seconds(61), None);
}

#[test]
fn a_test_gets_five_words_per_second() {
    assert_eq!(TestLengthEnum::Short.word_count(), 300);
    assert_eq!(TestLengthEnum::Long.word_count(), 600);
}
