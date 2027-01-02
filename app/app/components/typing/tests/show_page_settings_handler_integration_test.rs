//! `GET /api/page-settings` before any choice.

#[cfg(test)]
#[path = "support/new_trainer.rs"]
mod new_trainer;

use axum::http::StatusCode;
use new_trainer::first_answer;
use serde_json::json;

#[tokio::test]
async fn every_choice_is_told_before_one_was_made() {
    let answer = first_answer("/api/page-settings").await;

    let normal = json!({
        "enter_at_line_end": false,
        "keyboard": "standard",
        "layout": "qwerty",
        "keyboard_in_lessons": false,
        "keyboard_in_tests": false,
    });
    assert_eq!(answer, (StatusCode::OK, normal));
}
