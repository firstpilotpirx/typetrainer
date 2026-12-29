//! `GET /api/practice`: what can be trained.

use std::sync::Arc;

use axum::Json;
use axum::extract::State;

use super::error_response::ErrorResponse;
use super::practice_response::PracticeResponse;
use crate::core::application::typing_use_cases::TypingUseCases;

/// Answers with the groups of every kind of practice.
#[utoipa::path(
    get,
    path = "/api/practice",
    operation_id = "showPractice",
    tag = "practice",
    summary = "Show what can be trained",
    description = "Gives the groups of letters, combinations, words, numbers and symbols for the word list in use.",
    responses(
        (status = 200, description = "The groups", body = PracticeResponse),
        (status = 403, description = "Another site made the call", body = ErrorResponse),
    ),
)]
pub(crate) async fn show_practice(
    State(cases): State<Arc<TypingUseCases>>,
) -> Json<PracticeResponse> {
    Json(PracticeResponse::from(cases.practice.execute()))
}

#[cfg(test)]
#[path = "show_practice_handler_test.rs"]
mod show_practice_handler_test;
