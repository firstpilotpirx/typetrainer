//! `GET /api/page-settings`: the choices made on the page.

use std::sync::Arc;

use axum::Json;
use axum::extract::State;

use super::page_settings_response::PageSettingsResponse;
use crate::adapters::primary::typingtest::http::error_response::ErrorResponse;
use crate::core::application::typing_use_cases::TypingUseCases;

/// Answers with the kept choices.
#[utoipa::path(
    get,
    path = "/api/page-settings",
    operation_id = "showPageSettings",
    tag = "page-settings",
    summary = "Show the choices made on the page",
    description = "Gives the choices the trainer keeps for the page; without any choice a line ends with a space and the keyboard is a standard one with QWERTY.",
    responses(
        (status = 200, description = "The choices", body = PageSettingsResponse),
        (status = 403, description = "The call came from another site", body = ErrorResponse),
    ),
)]
pub(crate) async fn show_page_settings(
    State(cases): State<Arc<TypingUseCases>>,
) -> Json<PageSettingsResponse> {
    Json(PageSettingsResponse::from(
        cases.show_page_settings.execute(),
    ))
}

#[cfg(test)]
#[path = "show_page_settings_handler_test.rs"]
mod show_page_settings_handler_test;
