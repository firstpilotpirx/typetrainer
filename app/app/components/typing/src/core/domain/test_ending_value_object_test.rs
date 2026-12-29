use super::TestEndingValueObject;
use crate::core::domain::test_end_enum::TestEndEnum;
use crate::lib_test::length;

fn counted(seconds: u16, ended: TestEndEnum, elapsed_ms: u32) -> u32 {
    TestEndingValueObject { ended, elapsed_ms }.counted_ms(length(seconds))
}

#[test]
fn a_test_that_ran_out_of_time_counts_whole() {
    assert_eq!(counted(60, TestEndEnum::Time, 60_013), 60_000);
}

#[test]
fn a_longer_test_and_one_of_an_own_length_count_whole() {
    assert_eq!(counted(300, TestEndEnum::Time, 300_013), 300_000);
    assert_eq!(counted(90, TestEndEnum::Time, 90_013), 90_000);
}

#[test]
fn a_stopped_test_counts_the_time_typed_and_no_more_than_its_length() {
    assert_eq!(counted(60, TestEndEnum::Stopped, 12_500), 12_500);
    assert_eq!(counted(60, TestEndEnum::Stopped, 60_013), 60_000);
}
