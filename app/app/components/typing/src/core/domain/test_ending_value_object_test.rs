use super::TestEndingValueObject;
use crate::core::domain::test_end_enum::TestEndEnum;
use crate::core::domain::test_length_enum::TestLengthEnum;

fn counted(ended: TestEndEnum, elapsed_ms: u32) -> u32 {
    TestEndingValueObject { ended, elapsed_ms }.counted_ms(TestLengthEnum::Short)
}

#[test]
fn a_test_that_ran_out_of_time_counts_whole() {
    assert_eq!(counted(TestEndEnum::Time, 60_013), 60_000);
}

#[test]
fn a_stopped_test_counts_the_time_typed_and_no_more_than_its_length() {
    assert_eq!(counted(TestEndEnum::Stopped, 12_500), 12_500);
    assert_eq!(counted(TestEndEnum::Stopped, 60_013), 60_000);
}
