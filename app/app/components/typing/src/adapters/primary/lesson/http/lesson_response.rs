//! One lesson for the page.

use serde::Serialize;
use utoipa::ToSchema;

use crate::adapters::primary::ladder::http::ladder_line_response::LadderStepResponse;
use crate::core::domain::lesson::lesson_state_enum::LessonStateEnum;
use crate::core::domain::lesson::lesson_value_object::LessonValueObject;

/// How far a lesson came: a passed one is to repeat while it goes wrong again.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub(crate) enum LessonStateResponse {
    New,
    Begun,
    Passed,
    Repeat,
}

/// A lesson of one item, or a mix.
#[derive(Debug, PartialEq, Eq, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct LessonResponse {
    /// The letter, combination, digit or symbol itself; for a mix the id of its group.
    #[schema(min_length = 1)]
    pub(crate) name: String,
    /// Whether it is a mix.
    pub(crate) mix: bool,
    pub(crate) state: LessonStateResponse,
    /// The last step it reached; only a begun lesson has it.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub(crate) step: Option<LadderStepResponse>,
}

impl From<&LessonValueObject> for LessonResponse {
    fn from(lesson: &LessonValueObject) -> Self {
        let (state, step) = match lesson.state {
            LessonStateEnum::New => (LessonStateResponse::New, None),
            LessonStateEnum::Begun(step) => (LessonStateResponse::Begun, Some(step.into())),
            LessonStateEnum::Passed => (LessonStateResponse::Passed, None),
            LessonStateEnum::Repeat => (LessonStateResponse::Repeat, None),
        };
        Self {
            name: lesson.name.clone(),
            mix: lesson.mix,
            state,
            step,
        }
    }
}

#[cfg(test)]
#[path = "lesson_response_test.rs"]
mod lesson_response_test;
