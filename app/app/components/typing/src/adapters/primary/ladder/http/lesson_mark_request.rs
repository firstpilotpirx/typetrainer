//! The mark of a lesson the page sends back.

use serde::Deserialize;
use utoipa::ToSchema;

use crate::core::domain::ladder::lesson_mark_value_object::LessonMarkValueObject;

/// What makes a practice by steps a lesson.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct LessonMarkRequest {
    /// Whether words begin with a capital letter now and then; not for numbers and symbols.
    pub(crate) capitals: bool,
    /// The id of the group of a mix; left out for single items.
    pub(crate) mix: Option<String>,
}

impl From<LessonMarkRequest> for LessonMarkValueObject {
    fn from(request: LessonMarkRequest) -> Self {
        Self {
            capitals: request.capitals,
            mix: request.mix,
        }
    }
}

#[cfg(test)]
#[path = "lesson_mark_request_test.rs"]
mod lesson_mark_request_test;
