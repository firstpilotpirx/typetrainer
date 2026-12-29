//! `POST /api/tests/{id}/finish`: the end of a test.

use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};

use super::error_response::ErrorResponse;
use super::finish_test_request::FinishTestRequest;
use super::results_response::ResultsResponse;
use crate::core::application::finish_test_error::FinishTestError;
use crate::core::application::typing_use_cases::TypingUseCases;
use crate::core::domain::test_id_value_object::TestIdValueObject;

/// Ends the test and answers with its results.
#[utoipa::path(
    post,
    path = "/api/tests/{id}/finish",
    operation_id = "finishTest",
    tag = "tests",
    summary = "Finish a test",
    description = "Ends a test and gives its results. A second call gives the same results.",
    params(("id" = String, Path, description = "The id of the test", pattern = "^[0-9a-f]{32}$")),
    request_body = FinishTestRequest,
    responses(
        (status = 200, description = "The results", body = ResultsResponse),
        (status = 400, description = "The end is wrong", body = ErrorResponse),
        (status = 403, description = "The call came from another site", body = ErrorResponse),
        (status = 404, description = "No such test was typed", body = ErrorResponse),
        (status = 500, description = "The journal cannot be written", body = ErrorResponse),
    ),
)]
pub(crate) async fn finish_test(
    State(cases): State<Arc<TypingUseCases>>,
    Path(id): Path<String>,
    request: Result<Json<FinishTestRequest>, JsonRejection>,
) -> Result<Json<ResultsResponse>, ErrorResponse> {
    let Json(request) = request?;
    let result = TestIdValueObject::from_text(&id)
        .ok_or(FinishTestError::UnknownTest)
        .and_then(|test| cases.finish.execute(&test, request.into()));
    match result {
        Ok(result) => Ok(Json(ResultsResponse::from(&result))),
        Err(error @ FinishTestError::UnknownTest) => Err(ErrorResponse::not_found(&error)),
        Err(error @ FinishTestError::Journal(_)) => Err(ErrorResponse::internal(&error)),
    }
}

#[cfg(test)]
#[path = "finish_test_handler_test.rs"]
mod finish_test_handler_test;
