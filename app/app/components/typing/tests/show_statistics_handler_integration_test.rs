//! `GET /api/statistics` with a new journal and with wrong wishes.

#[cfg(test)]
#[path = "support/refusal.rs"]
mod refusal;

use axum::http::StatusCode;
use refusal::{first_answer, is_refused};
use serde_json::json;

#[tokio::test]
async fn nothing_typed_gives_statistics_without_tests() {
    for period in ["day", "week", "month", "year", "all"] {
        let address = format!("/api/statistics?period={period}&of=practice");
        let (status, answer) = first_answer(&address).await;

        let empty = json!({ "count": 0, "rows": [] });
        let expected = json!({
            "tests": 0, "points": [], "letters": empty, "combinations": empty, "words": empty,
        });
        assert_eq!((status, answer), (StatusCode::OK, expected), "{period}");
    }
}

#[tokio::test]
async fn a_wrong_wish_is_refused_with_a_message() {
    for wish in [
        "",
        "?period=month",
        "?of=tests",
        "?period=decade&of=tests",
        "?period=month&of=both",
        "?period=month&of=tests&rows=1",
    ] {
        assert!(
            is_refused(&format!("/api/statistics{wish}")).await,
            "{wish}"
        );
    }
}
