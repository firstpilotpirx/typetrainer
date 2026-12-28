//! `GET /api/status`: who answers here.

use axum::Json;
use axum::extract::State;

use super::error_response::ErrorResponse;
use super::status_response::StatusResponse;

/// Answers with the name and the version of the program.
#[utoipa::path(
    get,
    path = "/api/status",
    operation_id = "showStatus",
    tag = "trainer",
    summary = "Show the status",
    description = "Tells that the trainer runs, and its version.",
    responses(
        (status = 200, description = "The trainer runs", body = StatusResponse),
        (status = 403, description = "The call came from another site", body = ErrorResponse),
    ),
)]
pub(crate) async fn show_status(State(status): State<StatusResponse>) -> Json<StatusResponse> {
    Json(status)
}

#[cfg(test)]
#[path = "show_status_handler_test.rs"]
mod show_status_handler_test;
