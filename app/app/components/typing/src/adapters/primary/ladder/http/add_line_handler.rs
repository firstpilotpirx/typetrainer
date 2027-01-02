//! `POST /api/tests/{id}/lines`: the next line of a practice.

use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};

use super::add_line_request::AddLineRequest;
use super::add_line_response::AddLineResponse;
use crate::adapters::primary::typingtest::http::error_response::ErrorResponse;
use crate::core::application::ladder::add_line_error::AddLineError;
use crate::core::application::typing_use_cases::TypingUseCases;
use crate::core::domain::test_id_value_object::TestIdValueObject;

/// Answers with the line after those the page holds.
#[utoipa::path(
    post,
    path = "/api/tests/{id}/lines",
    operation_id = "addLine",
    tag = "tests",
    summary = "Get the next line",
    description = "Gives the next line of practice of mistakes by how the last one was typed. The same question gives the same line. When a lesson is over, no line is added and `done` is true.",
    params(("id" = String, Path, description = "The id of the test", pattern = "^[0-9a-f]{32}$")),
    request_body = AddLineRequest,
    responses(
        (status = 200, description = "The line", body = AddLineResponse),
        (status = 400, description = "The count is wrong or the test has no steps", body = ErrorResponse),
        (status = 403, description = "The call came from another site", body = ErrorResponse),
        (status = 404, description = "No such test is being typed", body = ErrorResponse),
        (status = 500, description = "The journal cannot be written", body = ErrorResponse),
    ),
)]
pub(crate) async fn add_line(
    State(cases): State<Arc<TypingUseCases>>,
    Path(id): Path<String>,
    request: Result<Json<AddLineRequest>, JsonRejection>,
) -> Result<Json<AddLineResponse>, ErrorResponse> {
    let Json(request) = request?;
    let added = TestIdValueObject::from_text(&id)
        .ok_or(AddLineError::UnknownTest)
        .and_then(|test| cases.ladder.add_line.execute(&test, request.have));
    match added {
        Ok(added) => Ok(Json(AddLineResponse::from(&added))),
        Err(error) => Err(refusal(&error)),
    }
}

fn refusal(error: &AddLineError) -> ErrorResponse {
    match error {
        AddLineError::UnknownTest => ErrorResponse::not_found(error),
        AddLineError::NoSteps | AddLineError::TooMany { .. } => ErrorResponse::bad_request(error),
        AddLineError::Random(_) | AddLineError::Journal(_) => ErrorResponse::internal(error),
    }
}

#[cfg(test)]
#[path = "add_line_handler_test.rs"]
mod add_line_handler_test;
