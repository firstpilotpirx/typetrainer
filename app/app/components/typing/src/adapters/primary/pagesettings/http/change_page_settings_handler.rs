//! `PUT /api/page-settings`: a choice to keep.

use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::http::StatusCode;

use super::change_page_settings_request::ChangePageSettingsRequest;
use crate::adapters::primary::typingtest::http::error_response::ErrorResponse;
use crate::core::application::typing_use_cases::TypingUseCases;

/// Keeps the choices for later tests and starts.
#[utoipa::path(
    put,
    path = "/api/page-settings",
    operation_id = "changePageSettings",
    tag = "page-settings",
    summary = "Keep the choices made on the page",
    description = "Changes the kept choices, also for the next starts of the trainer; one that is left out stays as it is.",
    request_body = ChangePageSettingsRequest,
    responses(
        (status = 204, description = "The choices are kept"),
        (status = 400, description = "The choices are wrong", body = ErrorResponse),
        (status = 403, description = "The call came from another site", body = ErrorResponse),
        (status = 500, description = "The choices cannot be written", body = ErrorResponse),
    ),
)]
pub(crate) async fn change_page_settings(
    State(cases): State<Arc<TypingUseCases>>,
    request: Result<Json<ChangePageSettingsRequest>, JsonRejection>,
) -> Result<StatusCode, ErrorResponse> {
    let Json(request) = request?;
    let kept = cases.page_settings.change.execute(request.into());
    kept.map_err(|error| ErrorResponse::internal(&error))?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
#[path = "change_page_settings_handler_test.rs"]
mod change_page_settings_handler_test;
