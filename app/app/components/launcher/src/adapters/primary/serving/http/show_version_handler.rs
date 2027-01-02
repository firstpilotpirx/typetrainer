//! `GET /api/version`: which version answers an open page.

use std::sync::Arc;

use axum::Json;
use axum::extract::State;

use super::error_response::ErrorResponse;
use super::version_response::VersionResponse;

/// Answers with the version of the program.
#[utoipa::path(
    get,
    path = "/api/version",
    operation_id = "showVersion",
    tag = "trainer",
    summary = "Show the version",
    description = "Tells an open page which version runs. The answer keeps its form in every later version.",
    responses(
        (status = 200, description = "The trainer runs", body = VersionResponse),
        (status = 403, description = "The call came from another site", body = ErrorResponse),
    ),
)]
pub(crate) async fn show_version(State(version): State<Arc<str>>) -> Json<VersionResponse> {
    Json(VersionResponse::new(&version))
}

#[cfg(test)]
#[path = "show_version_handler_test.rs"]
mod show_version_handler_test;
