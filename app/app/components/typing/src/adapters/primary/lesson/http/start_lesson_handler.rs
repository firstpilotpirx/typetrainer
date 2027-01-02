//! `POST /api/lessons`: a new lesson.

use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use axum::extract::rejection::JsonRejection;

use super::start_lesson_request::StartLessonRequest;
use super::start_lesson_response::StartLessonResponse;
use crate::adapters::primary::typingtest::http::error_response::ErrorResponse;
use crate::core::application::typing_use_cases::TypingUseCases;
use crate::core::domain::layout_enum::LayoutEnum;

/// Answers with what is trained and the first lines.
#[utoipa::path(
    post,
    path = "/api/lessons",
    operation_id = "startLesson",
    tag = "lessons",
    summary = "Start a lesson",
    description = "Gives a lesson of the named items or a mix of a group; it leaves no trace until it is typed.",
    request_body = StartLessonRequest,
    responses(
        (status = 200, description = "The new lesson", body = StartLessonResponse),
        (status = 400, description = "The wish is wrong or the word list has nothing for it", body = ErrorResponse),
        (status = 403, description = "The call came from another site", body = ErrorResponse),
        (status = 500, description = "There are no random numbers", body = ErrorResponse),
    ),
)]
pub(crate) async fn start_lesson(
    State(cases): State<Arc<TypingUseCases>>,
    request: Result<Json<StartLessonRequest>, JsonRejection>,
) -> Result<Json<StartLessonResponse>, ErrorResponse> {
    let Json(request) = request?;
    let (kind, capitals) = (request.what.into(), request.capitals);
    let layout = request.layout.map(LayoutEnum::from).unwrap_or_default();
    let choice = request
        .choice()
        .map_err(|reason| ErrorResponse::bad_request(&reason))?;
    let start = &cases.lessons.start;
    let started = start.execute(kind, choice, capitals, layout);
    let test = started.map_err(|error| ErrorResponse::no_new_test(&error))?;
    Ok(Json(StartLessonResponse::from(&test)))
}

#[cfg(test)]
#[path = "start_lesson_handler_test.rs"]
mod start_lesson_handler_test;
