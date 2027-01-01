//! `GET /api/statistics/tests` with a new journal and with wrong wishes.

#[cfg(test)]
#[path = "support/refusal.rs"]
mod refusal;

use axum::http::StatusCode;
use refusal::{first_answer, is_refused};
use serde_json::json;

#[tokio::test]
async fn nothing_typed_gives_an_empty_list() {
    let (status, answer) = first_answer("/api/statistics/tests?period=all&of=tests").await;

    let corrections = json!({
        "mistakes": 0, "corrected": 0, "left": 0, "erased": 0, "seconds": 0.0, "share": 0.0,
    });
    let expected = json!({ "count": 0, "corrections": corrections, "rows": [] });
    assert_eq!((status, answer), (StatusCode::OK, expected));
}

#[tokio::test]
async fn a_wrong_wish_is_refused_with_a_message() {
    for wish in ["", "?period=month", "?period=month&of=both"] {
        let address = format!("/api/statistics/tests{wish}");
        assert!(is_refused(&address).await, "{wish}");
    }
}
