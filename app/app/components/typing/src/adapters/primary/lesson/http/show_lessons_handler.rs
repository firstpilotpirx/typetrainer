//! `GET /api/lessons`: the courses and what is passed.

use std::sync::Arc;

use axum::Json;
use axum::extract::{Query, State};

use super::lesson_list_response::LessonListResponse;
use super::show_lessons_request::ShowLessonsRequest;
use crate::adapters::primary::pagesettings::http::layout_request::LayoutRequest;
use crate::adapters::primary::statistics::http::show_statistics_handler::QueryRequest;
use crate::adapters::primary::typingtest::http::error_response::ErrorResponse;
use crate::core::application::typing_use_cases::TypingUseCases;

/// Answers with every course, the letters by the named layout.
#[utoipa::path(
    get,
    path = "/api/lessons",
    operation_id = "showLessons",
    tag = "lessons",
    summary = "Show the courses",
    description = "Gives the lessons of letters, combinations, words, numbers and symbols for the word list in use, and how far each one came. The letters stand by the rows of the layout.",
    params(ShowLessonsRequest),
    responses(
        (status = 200, description = "The courses", body = LessonListResponse),
        (status = 400, description = "There is no such layout", body = ErrorResponse),
        (status = 403, description = "The call came from another site", body = ErrorResponse),
    ),
)]
pub(crate) async fn show_lessons(
    State(cases): State<Arc<TypingUseCases>>,
    request: QueryRequest<ShowLessonsRequest>,
) -> Result<Json<LessonListResponse>, ErrorResponse> {
    courses_of(&cases, request).map(Json)
}

fn courses_of(
    cases: &TypingUseCases,
    request: QueryRequest<ShowLessonsRequest>,
) -> Result<LessonListResponse, ErrorResponse> {
    let Query(ShowLessonsRequest { layout }) = request?;
    let courses = cases.lessons.show.execute(LayoutRequest::meant(layout));
    Ok(LessonListResponse::from(courses.as_slice()))
}

#[cfg(test)]
#[path = "show_lessons_handler_test.rs"]
mod show_lessons_handler_test;
