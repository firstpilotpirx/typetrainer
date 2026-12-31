use super::{LadderStepEnum, TrainedMistakeValueObject};
use crate::core::domain::practice::practice_kind_enum::PracticeKindEnum;
use crate::lib_test::spot;

#[test]
fn a_passed_mistake_is_not_one_that_stopped_at_the_last_step() {
    let passed = TrainedMistakeValueObject {
        spot: spot(PracticeKindEnum::Letters, "b"),
        first_right: 84_000,
        last_right: 97_000,
        step: LadderStepEnum::Mixed,
        passed: true,
    };
    let stopped = TrainedMistakeValueObject {
        passed: false,
        ..passed.clone()
    };

    assert_ne!(passed, stopped);
}
