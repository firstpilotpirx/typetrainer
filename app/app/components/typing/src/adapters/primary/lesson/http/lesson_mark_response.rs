//! What makes a practice by steps a lesson.

use serde::Serialize;
use utoipa::ToSchema;

use crate::core::domain::ladder::lesson_mark_value_object::LessonMarkValueObject;

/// The mark of a lesson.
#[derive(Debug, PartialEq, Eq, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct LessonMarkResponse {
    /// Whether words begin with a capital letter now and then.
    pub(crate) capitals: bool,
    /// The id of the group of a mix; left out for single items.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub(crate) mix: Option<String>,
}

impl From<Option<&LessonMarkValueObject>> for LessonMarkResponse {
    fn from(lesson: Option<&LessonMarkValueObject>) -> Self {
        Self {
            capitals: lesson.is_some_and(|lesson| lesson.capitals),
            mix: lesson.and_then(|lesson| lesson.mix.clone()),
        }
    }
}

#[cfg(test)]
#[path = "lesson_mark_response_test.rs"]
mod lesson_mark_response_test;
