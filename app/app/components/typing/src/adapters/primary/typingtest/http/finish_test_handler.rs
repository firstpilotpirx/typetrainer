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
