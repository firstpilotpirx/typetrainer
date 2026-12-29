//! `POST /api/tests`: a new test of the first two lengths, for callers of version 0.1.

use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use axum::extract::rejection::JsonRejection;

use super::error_response::ErrorResponse;
use super::start_test_request::StartTestRequest;
use super::start_test_response::StartTestResponse;
use super::start_timed_test_handler::start_timed_test;
use super::start_timed_test_request::StartTimedTestRequest;
use crate::core::application::typing_use_cases::TypingUseCases;

/// The lengths version 0.1 knew.
const FIRST_LENGTHS: [u16; 2] = [60, 120];

/// Answers with a new test of 60 or 120 seconds.
#[utoipa::path(
    post,
    path = "/api/tests",
    operation_id = "startTest",
    tag = "tests",
    summary = "Start a test of 60 or 120 seconds",
    description = "The call of version 0.1; `POST /api/timed-tests` takes every length.",
    request_body = StartTestRequest,
    responses(
        (status = 200, description = "The new test", body = StartTestResponse),
        (status = 400, description = "The length is not 60 or 120", body = ErrorResponse),
        (status = 403, description = "Another site made the call", body = ErrorResponse),
        (status = 500, description = "No random numbers", body = ErrorResponse),
    ),
)]
pub(crate) async fn start_test(
    cases: State<Arc<TypingUseCases>>,
    request: Result<Json<StartTestRequest>, JsonRejection>,
) -> Result<Json<StartTestResponse>, ErrorResponse> {
    let Json(StartTestRequest { seconds }) = request?;
    if !FIRST_LENGTHS.contains(&seconds) {
        return Err(ErrorResponse::bad_request(&"seconds is 60 or 120"));
    }
    let wish = StartTimedTestRequest {
        seconds,
        practice: None,
    };
    let Json(test) = start_timed_test(cases, Ok(Json(wish))).await?;
    Ok(Json(test.into()))
}

#[cfg(test)]
#[path = "start_test_handler_test.rs"]
mod start_test_handler_test;
