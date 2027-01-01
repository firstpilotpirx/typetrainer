use super::{StatisticsKindEnum, TestStartValueObject};
use crate::PracticeKindEnum;
use crate::lib_test::{practice, start, start_by_steps};

#[test]
fn tests_and_practice_are_apart() {
    let test = start("their");
    let trained = TestStartValueObject {
        practice: Some(practice(PracticeKindEnum::Letters, "all", &[])),
        ..start("their")
    };
    let by_steps = start_by_steps(&["bnbn"]);
    let held =
        |kind: StatisticsKindEnum| [&test, &trained, &by_steps].map(|start| kind.holds(start));

    assert_eq!(held(StatisticsKindEnum::Tests), [true, false, false]);
    assert_eq!(held(StatisticsKindEnum::Practice), [false, true, true]);
    assert_eq!(held(StatisticsKindEnum::Both), [true, true, true]);
}
