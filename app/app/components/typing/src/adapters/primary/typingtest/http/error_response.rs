//! The answer to a call that failed.

use std::collections::BTreeMap;

use axum::Json;
use axum::extract::rejection::{JsonRejection, QueryRejection};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use utoipa::openapi::{ContentBuilder, Ref, RefOr, Response as Described, ResponseBuilder};
use utoipa::{IntoResponses, ToSchema};

use crate::core::application::start_test_error::StartTestError;

/// Tells the page what went wrong.
#[derive(Debug, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct ErrorResponse {
    #[serde(skip)]
    status: StatusCode,
    /// The reason, for the user.
    message: String,
}

impl ErrorResponse {
    /// The caller sent something wrong.
    pub(crate) fn bad_request(message: &impl ToString) -> Self {
        Self {
            status: StatusCode::BAD_REQUEST,
            message: message.to_string(),
        }
    }

    /// There is nothing at this address.
    pub(crate) fn not_found(message: &impl ToString) -> Self {
        Self {
            status: StatusCode::NOT_FOUND,
            message: message.to_string(),
        }
    }

    /// No results are known for that test.
    pub(crate) fn no_finished_test() -> Self {
        Self::not_found(&"no such test was finished")
    }

    /// There is no new test; a wrong practice is the fault of the caller.
    pub(crate) fn no_new_test(error: &StartTestError) -> Self {
        match error {
            StartTestError::Random(_) => Self::internal(error),
            StartTestError::Practice(_) => Self::bad_request(error),
        }
    }

    /// The trainer could not do its part.
    pub(crate) fn internal(message: &impl ToString) -> Self {
        Self {
            status: StatusCode::INTERNAL_SERVER_ERROR,
            message: message.to_string(),
        }
    }
}

impl From<JsonRejection> for ErrorResponse {
    fn from(rejection: JsonRejection) -> Self {
        Self::bad_request(&rejection)
    }
}

impl From<QueryRejection> for ErrorResponse {
    fn from(rejection: QueryRejection) -> Self {
        Self::bad_request(&rejection)
    }
}

impl IntoResponse for ErrorResponse {
    fn into_response(self) -> Response {
        (self.status, Json(self)).into_response()
    }
}

/// The failures of every call that reads the journal, for the description of the calls.
impl IntoResponses for ErrorResponse {
    fn responses() -> BTreeMap<String, RefOr<Described>> {
        [
            ("403", "The call came from another site"),
            ("500", "The journal cannot be read"),
        ]
        .map(|(status, description)| {
            let message = ContentBuilder::new()
                .schema(Some(Ref::from_schema_name(Self::name())))
                .build();
            let described = ResponseBuilder::new()
                .description(description)
                .content("application/json", message)
                .build();
            (status.to_owned(), RefOr::T(described))
        })
        .into()
    }
}

#[cfg(test)]
#[path = "error_response_test.rs"]
mod error_response_test;
