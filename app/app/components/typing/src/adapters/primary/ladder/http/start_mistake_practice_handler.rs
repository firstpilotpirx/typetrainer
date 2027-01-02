//! `POST /api/mistake-practice`: a new practice of mistakes.

use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use axum::extract::rejection::JsonRejection;

use super::start_mistake_practice_request::StartMistakePracticeRequest;
use super::start_mistake_practice_response::StartMistakePracticeResponse;
use crate::adapters::primary::typingtest::http::error_response::ErrorResponse;
use crate::core::application::typing_use_cases::TypingUseCases;
use crate::core::domain::layout_enum::LayoutEnum;

/// Answers with the picked mistakes and the first lines.
#[utoipa::path(
    post,
    path = "/api/mistake-practice",
    operation_id = "startMistakePractice",
    tag = "practice",
    summary = "Start practice of mistakes",
    description = "Gives practice by steps of the worst mistakes or of the named ones; it leaves no trace until it is typed.",
    request_body = StartMistakePracticeRequest,
    responses(
        (status = 200, description = "The new practice", body = StartMistakePracticeResponse),
        (status = 400, description = "The wish is wrong or there is nothing to train", body = ErrorResponse),
        (status = 403, description = "The call came from another site", body = ErrorResponse),
        (status = 500, description = "There are no random numbers", body = ErrorResponse),
    ),
)]
pub(crate) async fn start_mistake_practice(
    State(cases): State<Arc<TypingUseCases>>,
    request: Result<Json<StartMistakePracticeRequest>, JsonRejection>,
) -> Result<Json<StartMistakePracticeResponse>, ErrorResponse> {
    let Json(request) = request?;
    let layout = request.layout.map(LayoutEnum::from).unwrap_or_default();
    let (length, choice) = request
        .wish()
        .map_err(|reason| ErrorResponse::bad_request(&reason))?;
    let started = cases.ladder.start.execute(length, choice, layout);
    let test = started.map_err(|error| ErrorResponse::no_new_test(&error))?;
    Ok(Json(StartMistakePracticeResponse::from(&test)))
}

#[cfg(test)]
#[path = "start_mistake_practice_handler_test.rs"]
mod start_mistake_practice_handler_test;
