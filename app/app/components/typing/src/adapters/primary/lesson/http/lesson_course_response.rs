//! One course for the page.

use serde::Serialize;
use utoipa::ToSchema;

use super::lesson_response::LessonResponse;
use crate::adapters::primary::weakspot::http::practice_kind_response::PracticeKindResponse;
use crate::core::domain::lesson::lesson_course_value_object::LessonCourseValueObject;
use crate::core::domain::lesson::lesson_part_value_object::LessonPartValueObject;

/// Lessons shown under one title.
#[derive(Debug, PartialEq, Eq, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct LessonPartResponse {
    /// The name of the part in the calls.
    pub(crate) id: String,
    /// In the order to type them.
    #[schema(min_items = 1)]
    pub(crate) lessons: Vec<LessonResponse>,
}

/// The lessons of one kind.
#[derive(Debug, PartialEq, Eq, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct LessonCourseResponse {
    pub(crate) what: PracticeKindResponse,
    /// How many lessons are passed, those to repeat among them.
    pub(crate) passed: usize,
    /// How many lessons the course has.
    pub(crate) total: usize,
    pub(crate) parts: Vec<LessonPartResponse>,
    /// The lesson to offer; left out when all are passed and none is to repeat.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub(crate) next: Option<LessonResponse>,
}

impl From<&LessonPartValueObject> for LessonPartResponse {
    fn from(part: &LessonPartValueObject) -> Self {
        Self {
            id: part.id.clone(),
            lessons: part.lessons.iter().map(LessonResponse::from).collect(),
        }
    }
}

impl From<&LessonCourseValueObject> for LessonCourseResponse {
    fn from(course: &LessonCourseValueObject) -> Self {
        Self {
            what: course.kind.into(),
            passed: course.passed(),
            total: course.total(),
            parts: course.parts.iter().map(LessonPartResponse::from).collect(),
            next: course.next().map(LessonResponse::from),
        }
    }
}

#[cfg(test)]
#[path = "lesson_course_response_test.rs"]
mod lesson_course_response_test;
