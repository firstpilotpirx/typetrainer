//! `GET /api/mistake-practice`: what practice of mistakes would train.

use std::sync::Arc;

use axum::Json;
use axum::extract::State;

use super::mistake_practice_response::MistakePracticeResponse;
use crate::adapters::primary::typingtest::http::error_response::ErrorResponse;
use crate::core::application::typing_use_cases::TypingUseCases;

/// Answers with the mistakes of every choice.
#[utoipa::path(
    get,
    path = "/api/mistake-practice",
    operation_id = "showMistakePractice",
    tag = "practice",
    summary = "Show what practice of mistakes trains",
    description = "Gives the mistakes practice by steps would train now, for all kinds together and for each kind.",
    responses(
        (status = 200, description = "The mistakes of every choice", body = MistakePracticeResponse),
        (status = 403, description = "The call came from another site", body = ErrorResponse),
    ),
)]
pub(crate) async fn show_mistake_practice(
    State(cases): State<Arc<TypingUseCases>>,
) -> Json<MistakePracticeResponse> {
    let pick = |wish| cases.ladder.show.execute(wish);
    Json(MistakePracticeResponse::of(pick))
}

#[cfg(test)]
#[path = "show_mistake_practice_handler_test.rs"]
mod show_mistake_practice_handler_test;
