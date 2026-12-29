//! `GET /api/weak-spots`: the report over all tests.

use std::sync::Arc;

use axum::Json;
use axum::extract::State;

use super::weak_spot_report_response::WeakSpotReportResponse;
use crate::adapters::primary::typingtest::http::error_response::ErrorResponse;
use crate::core::application::typing_use_cases::TypingUseCases;

/// Answers with the weak spots over all finished tests.
#[utoipa::path(
    get,
    path = "/api/weak-spots",
    operation_id = "showWeakSpots",
    tag = "weak-spots",
    summary = "Show the weak spots",
    description = "Gives the letters, combinations, words and symbols the user is weak in, and the letters mixed up, over all finished tests.",
    responses(
        (status = 200, description = "The report", body = WeakSpotReportResponse),
        (status = 403, description = "The call came from another site", body = ErrorResponse),
    ),
)]
pub(crate) async fn show_weak_spots(
    State(cases): State<Arc<TypingUseCases>>,
) -> Json<WeakSpotReportResponse> {
    Json(WeakSpotReportResponse::from(&cases.weak_spots.execute()))
}

#[cfg(test)]
#[path = "show_weak_spots_handler_test.rs"]
mod show_weak_spots_handler_test;
