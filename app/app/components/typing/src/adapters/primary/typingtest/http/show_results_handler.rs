//! `GET /api/tests/{id}/results`: the results of a finished test.

use std::sync::Arc;

use axum::Json;
use axum::extract::{Path, State};

use super::error_response::ErrorResponse;
use super::results_response::ResultsResponse;
use crate::core::application::typing_use_cases::TypingUseCases;
use crate::core::domain::test_id_value_object::TestIdValueObject;

/// Answers with the results the end of the test gave.
pub(crate) async fn show_results(
    State(cases): State<Arc<TypingUseCases>>,
    Path(id): Path<String>,
) -> Result<Json<ResultsResponse>, ErrorResponse> {
    TestIdValueObject::from_text(&id)
        .and_then(|test| cases.show.execute(&test))
        .map(|result| Json(ResultsResponse::from(&result)))
        .ok_or_else(|| ErrorResponse::not_found(&"no such test was finished"))
}

#[cfg(test)]
#[path = "show_results_handler_test.rs"]
mod show_results_handler_test;
