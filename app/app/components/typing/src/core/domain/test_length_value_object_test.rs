use super::TestLengthValueObject;
use crate::lib_test::length;

#[test]
fn every_whole_number_of_seconds_from_10_to_300_is_a_length() {
    let taken =
        |seconds| TestLengthValueObject::from_seconds(seconds).map(TestLengthValueObject::seconds);

    assert_eq!([10, 90, 300].map(taken), [Some(10), Some(90), Some(300)]);
    assert_eq!([9, 301].map(taken), [None, None]);
}

#[test]
fn a_test_gets_five_words_per_second() {
    assert_eq!(length(60).word_count(), 300);
    assert_eq!(length(300).word_count(), 1_500);
}

#[test]
fn five_minutes_are_300_seconds_long() {
    assert_eq!(length(300).milliseconds(), 300_000);
}
