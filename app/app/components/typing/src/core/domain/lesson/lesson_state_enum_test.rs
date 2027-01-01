use super::LessonStateEnum;
use crate::core::domain::ladder::ladder_step_enum::LadderStepEnum;

#[test]
fn a_lesson_to_repeat_is_still_passed() {
    let states = [
        LessonStateEnum::New,
        LessonStateEnum::Begun(LadderStepEnum::Mixed),
        LessonStateEnum::Passed,
        LessonStateEnum::Repeat,
    ];

    assert_eq!(
        states.map(LessonStateEnum::is_passed),
        [false, false, true, true]
    );
}
