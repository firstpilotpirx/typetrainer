//! `POST /api/timed-tests`: a new test of any length.

use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use axum::extract::rejection::JsonRejection;

use super::error_response::ErrorResponse;
use super::start_timed_test_request::{REFUSED_LENGTH, StartTimedTestRequest};
use super::start_timed_test_response::StartTimedTestResponse;
use crate::core::application::typing_use_cases::TypingUseCases;
use crate::core::domain::test_length_value_object::TestLengthValueObject;

/// Answers with a new test of the wished length.
#[utoipa::path(
    post,
    path = "/api/timed-tests",
    operation_id = "startTimedTest",
    tag = "tests",
    summary = "Start a test of any length",
    description = "Gives a new test of random words; it leaves no trace until it is typed.",
    request_body = StartTimedTestRequest,
    responses(
        (status = 200, description = "The new test", body = StartTimedTestResponse),
        (status = 400, description = "The length is wrong", body = ErrorResponse),
        (status = 403, description = "The call came from another site", body = ErrorResponse),
        (status = 500, description = "There are no random numbers", body = ErrorResponse),
    ),
)]
pub(crate) async fn start_timed_test(
    State(cases): State<Arc<TypingUseCases>>,
    request: Result<Json<StartTimedTestRequest>, JsonRejection>,
) -> Result<Json<StartTimedTestResponse>, ErrorResponse> {
    let Json(request) = request?;
    let length = TestLengthValueObject::from_seconds(request.seconds)
        .ok_or_else(|| ErrorResponse::bad_request(&REFUSED_LENGTH))?;
    let test = cases
        .start
        .execute(length, None)
        .map_err(|error| ErrorResponse::no_new_test(&error))?;
    Ok(Json(StartTimedTestResponse::from(&test)))
}

#[cfg(test)]
#[path = "start_timed_test_handler_test.rs"]
mod start_timed_test_handler_test;
