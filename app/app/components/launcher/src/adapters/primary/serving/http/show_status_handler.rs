//! `GET /api/status`: who answers here.

use std::sync::Arc;

use axum::Json;
use axum::extract::State;

use super::error_response::ErrorResponse;
use super::status_response::StatusResponse;
use crate::core::application::watch_typing_use_case::WatchTypingUseCase;

/// The version of the program, and who knows whether someone types.
pub(crate) type StatusSource = (Arc<str>, Arc<WatchTypingUseCase>);

/// Answers with the name and the version of the program, and whether someone types.
#[utoipa::path(
    get,
    path = "/api/status",
    operation_id = "showStatus",
    tag = "trainer",
    summary = "Show the status",
    description = "Tells that the trainer runs, its version, and whether someone is typing.",
    responses(
        (status = 200, description = "The trainer runs", body = StatusResponse),
        (status = 403, description = "The call came from another site", body = ErrorResponse),
    ),
)]
pub(crate) async fn show_status(
    State((version, typing)): State<StatusSource>,
) -> Json<StatusResponse> {
    Json(StatusResponse::new(&version, typing.is_typing()))
}

#[cfg(test)]
#[path = "show_status_handler_test.rs"]
mod show_status_handler_test;
