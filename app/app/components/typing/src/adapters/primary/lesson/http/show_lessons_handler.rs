//! `GET /api/lessons`: the courses and what is passed.

use std::sync::Arc;

use axum::Json;
use axum::extract::State;

use super::lesson_list_response::LessonListResponse;
use crate::adapters::primary::typingtest::http::error_response::ErrorResponse;
use crate::core::application::typing_use_cases::TypingUseCases;

/// Answers with every course.
#[utoipa::path(
    get,
    path = "/api/lessons",
    operation_id = "showLessons",
    tag = "lessons",
    summary = "Show the courses",
    description = "Gives the lessons of letters, combinations, words, numbers and symbols for the word list in use, and how far each one came.",
    responses(
        (status = 200, description = "The courses", body = LessonListResponse),
        (status = 403, description = "The call came from another site", body = ErrorResponse),
    ),
)]
pub(crate) async fn show_lessons(
    State(cases): State<Arc<TypingUseCases>>,
) -> Json<LessonListResponse> {
    let courses = cases.lessons.show.execute();
    Json(LessonListResponse::from(courses.as_slice()))
}

#[cfg(test)]
#[path = "show_lessons_handler_test.rs"]
mod show_lessons_handler_test;
