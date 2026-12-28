//! `POST /api/tests/{id}/keys`: keys to record.

use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::http::StatusCode;

use super::error_response::ErrorResponse;
use super::record_keys_request::{RecordKeysRequest, batch};
use crate::core::application::record_keys_error::RecordKeysError;
use crate::core::application::typing_use_cases::TypingUseCases;
use crate::core::domain::test_id_value_object::TestIdValueObject;
use crate::core::domain::test_start_value_object::TestStartValueObject;

/// Records the keys that are not recorded yet.
pub(crate) async fn record_keys(
    State(cases): State<Arc<TypingUseCases>>,
    Path(id): Path<String>,
    request: Result<Json<RecordKeysRequest>, JsonRejection>,
) -> Result<StatusCode, ErrorResponse> {
    let Json(request) = request?;
    let test = TestIdValueObject::from_text(&id)
        .ok_or_else(|| ErrorResponse::bad_request(&"the id of the test is wrong"))?;
    let start = request
        .start
        .map(TestStartValueObject::try_from)
        .transpose()
        .map_err(|error| ErrorResponse::bad_request(&error))?;
    let keys = batch(request.keys).map_err(|error| ErrorResponse::bad_request(&error))?;
    match cases.record.execute(&test, start, keys) {
        Ok(()) => Ok(StatusCode::NO_CONTENT),
        Err(error @ RecordKeysError::NoStart) => Err(ErrorResponse::bad_request(&error)),
        Err(error @ RecordKeysError::Journal(_)) => Err(ErrorResponse::internal(&error)),
    }
}

#[cfg(test)]
#[path = "record_keys_handler_test.rs"]
mod record_keys_handler_test;
