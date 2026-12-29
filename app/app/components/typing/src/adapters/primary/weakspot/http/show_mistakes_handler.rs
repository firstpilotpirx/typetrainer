//! `GET /api/practice/mistakes`: what practice by mistakes would train.

use std::sync::Arc;

use axum::Json;
use axum::extract::State;

use super::mistakes_response::MistakesResponse;
use crate::adapters::primary::typingtest::http::error_response::ErrorResponse;
use crate::core::application::typing_use_cases::TypingUseCases;

/// Answers with the worst mistakes of every group of practice.
#[utoipa::path(
    get,
    path = "/api/practice/mistakes",
    operation_id = "showMistakes",
    tag = "practice",
    summary = "Show what practice by mistakes trains",
    description = "Gives the worst mistakes of the user for every group of practice, over all finished tests.",
    responses(
        (status = 200, description = "The mistakes of the groups", body = MistakesResponse),
        (status = 403, description = "Another site made the call", body = ErrorResponse),
    ),
)]
pub(crate) async fn show_mistakes(
    State(cases): State<Arc<TypingUseCases>>,
) -> Json<MistakesResponse> {
    let mistakes = cases.mistakes.execute();
    Json(MistakesResponse::from(mistakes.as_slice()))
}

#[cfg(test)]
#[path = "show_mistakes_handler_test.rs"]
mod show_mistakes_handler_test;
