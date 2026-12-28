use super::JournalRecordEnum;
use crate::core::domain::test_end_enum::TestEndEnum;
use crate::core::domain::test_ending_value_object::TestEndingValueObject;
use crate::core::domain::test_id_value_object::TestIdValueObject;

#[test]
fn the_same_fact_about_another_test_is_another_record() {
    let finished = |low| JournalRecordEnum::TestFinished {
        test: TestIdValueObject::from_numbers(0, low),
        ending: TestEndingValueObject {
            ended: TestEndEnum::Time,
            elapsed_ms: 60_000,
        },
    };

    assert_eq!(finished(1), finished(1));
    assert_ne!(finished(1), finished(2));
}
