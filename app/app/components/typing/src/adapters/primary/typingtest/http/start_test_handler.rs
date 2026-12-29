//! `POST /api/tests`: a new test.

use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use axum::extract::rejection::JsonRejection;

use super::error_response::ErrorResponse;
use super::start_test_request::StartTestRequest;
use super::start_test_response::StartTestResponse;
use crate::core::application::typing_use_cases::TypingUseCases;
use crate::core::domain::test_length_enum::TestLengthEnum;

/// Answers with a new test of the wished length.
#[utoipa::path(
    post,
    path = "/api/tests",
    operation_id = "startTest",
    tag = "tests",
    summary = "Start a test",
    description = "Gives a new test of random words; it leaves no trace until it is typed.",
    request_body = StartTestRequest,
    responses(
        (status = 200, description = "The new test", body = StartTestResponse),
        (status = 400, description = "The length is wrong", body = ErrorResponse),
        (status = 403, description = "The call came from another site", body = ErrorResponse),
        (status = 500, description = "There are no random numbers", body = ErrorResponse),
    ),
)]
pub(crate) async fn start_test(
    State(cases): State<Arc<TypingUseCases>>,
    request: Result<Json<StartTestRequest>, JsonRejection>,
) -> Result<Json<StartTestResponse>, ErrorResponse> {
    let Json(request) = request?;
    let length = TestLengthEnum::from_seconds(request.seconds)
        .ok_or_else(|| ErrorResponse::bad_request(&"seconds is 60 or 120"))?;
    let test = cases
        .start
        .execute(length)
        .map_err(|error| ErrorResponse::internal(&error))?;
    Ok(Json(StartTestResponse::from(&test)))
}

#[cfg(test)]
#[path = "start_test_handler_test.rs"]
mod start_test_handler_test;
