use super::{ChosenTestValueObject, PeriodPartEnum, TestEndingValueObject, UnfinishedTestEntity};
use crate::TestEndEnum;
use crate::lib_test::start;

#[test]
fn a_stopped_test_covers_the_time_typed() {
    let test = ChosenTestValueObject {
        part: PeriodPartEnum::Now,
        typed: UnfinishedTestEntity::new(start("their")),
        ending: TestEndingValueObject {
            ended: TestEndEnum::Stopped,
            elapsed_ms: 15_000,
        },
    };

    assert_eq!(test.counted_ms(), 15_000);
}
