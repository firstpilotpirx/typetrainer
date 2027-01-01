//! What a new trainer answers to a right and to a wrong wish.

#[path = "new_trainer.rs"]
mod new_trainer;

use axum::http::StatusCode;

use new_trainer::first_answer;
use serde_json::Value;

/// What the trainer answers to a right wish.
pub(crate) async fn right_answer(address: &str) -> Value {
    let (status, answer) = first_answer(address).await;
    assert_eq!(status, StatusCode::OK, "{address}: {answer}");
    answer
}

/// Whether the trainer refuses the wish with a reason for the user.
pub(crate) async fn is_refused(address: &str) -> bool {
    let (status, answer) = first_answer(address).await;
    status == StatusCode::BAD_REQUEST && answer["message"].is_string()
}
