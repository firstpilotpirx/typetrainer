//! How far a lesson came.

use crate::core::domain::ladder::ladder_step_enum::LadderStepEnum;

/// What the user sees of a lesson.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LessonStateEnum {
    New,
    /// Not passed; the last step reached.
    Begun(LadderStepEnum),
    Passed,
    /// Passed, and its item is weak by mistakes now.
    Repeat,
}

impl LessonStateEnum {
    pub(crate) fn is_passed(self) -> bool {
        match self {
            Self::Passed | Self::Repeat => true,
            Self::New | Self::Begun(_) => false,
        }
    }
}

#[cfg(test)]
#[path = "lesson_state_enum_test.rs"]
mod lesson_state_enum_test;
