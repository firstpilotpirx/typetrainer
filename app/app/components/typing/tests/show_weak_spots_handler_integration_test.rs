//! `GET /api/weak-spots` and `GET /api/practice/mistakes` with a journal that is new.

#[cfg(test)]
#[path = "support/new_trainer.rs"]
mod new_trainer;

use axum::http::StatusCode;
use new_trainer::first_answer;
use serde_json::json;

#[tokio::test]
async fn nothing_typed_gives_too_few_samples_everywhere() {
    let (report_status, report) = first_answer("/api/weak-spots").await;
    let (mistakes_status, mistakes) = first_answer("/api/practice/mistakes").await;

    let too_few = json!({ "state": "too_few", "spots": [] });
    let expected = json!({
        "letters": too_few, "combinations": too_few, "words": too_few, "symbols": too_few,
        "mixed_up": [], "keyboard_letters": [],
    });
    assert_eq!((report_status, report), (StatusCode::OK, expected));
    assert_eq!(mistakes_status, StatusCode::OK);
    let hands =
        ["all", "left-hand", "right-hand"].map(|id| json!({ "id": id, "mistakes": too_few }));
    assert_eq!(mistakes["numbers"], json!(hands));
}
