//! Every course for the page.

use serde::Serialize;
use utoipa::ToSchema;

use super::lesson_course_response::LessonCourseResponse;
use crate::core::domain::lesson::lesson_course_value_object::LessonCourseValueObject;

/// The courses in the order to show.
#[derive(Debug, PartialEq, Eq, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct LessonListResponse {
    pub(crate) courses: Vec<LessonCourseResponse>,
}

impl From<&[LessonCourseValueObject]> for LessonListResponse {
    fn from(courses: &[LessonCourseValueObject]) -> Self {
        Self {
            courses: courses.iter().map(LessonCourseResponse::from).collect(),
        }
    }
}

#[cfg(test)]
#[path = "lesson_list_response_test.rs"]
mod lesson_list_response_test;
