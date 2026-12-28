//! `POST /api/tests`: a new test.

use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use axum::extract::rejection::JsonRejection;

use super::error_response::ErrorResponse;
use super::start_test_request::StartTestRequest;
use super::start_test_response::StartTestResponse;
use crate::core::application::start_test_use_case::StartTestUseCase;
use crate::core::domain::test_length_enum::TestLengthEnum;

/// Answers with a new test of the wished length.
pub(crate) async fn start_test(
    State(start): State<Arc<StartTestUseCase>>,
    request: Result<Json<StartTestRequest>, JsonRejection>,
) -> Result<Json<StartTestResponse>, ErrorResponse> {
    let Json(request) = request.map_err(|error| ErrorResponse::bad_request(&error))?;
    let length = TestLengthEnum::from_seconds(request.seconds)
        .ok_or_else(|| ErrorResponse::bad_request(&"seconds is 60 or 120"))?;
    let test = start
        .execute(length)
        .map_err(|error| ErrorResponse::internal(&error))?;
    Ok(Json(StartTestResponse::from(&test)))
}

#[cfg(test)]
#[path = "start_test_handler_test.rs"]
mod start_test_handler_test;
