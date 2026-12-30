use super::{StatisticsKindEnum, TestStartValueObject};
use crate::PracticeKindEnum;
use crate::lib_test::{practice, start};

#[test]
fn tests_and_practice_are_apart() {
    let test = start("their");
    let trained = TestStartValueObject {
        practice: Some(practice(PracticeKindEnum::Letters, "all", &[])),
        ..start("their")
    };
    let held = |kind: StatisticsKindEnum| [&test, &trained].map(|start| kind.holds(start));

    assert_eq!(held(StatisticsKindEnum::Tests), [true, false]);
    assert_eq!(held(StatisticsKindEnum::Practice), [false, true]);
}
