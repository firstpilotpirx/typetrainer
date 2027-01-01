//! `GET /api/statistics/weak` with a new journal and with wrong wishes.

#[cfg(test)]
#[path = "support/refusal.rs"]
mod refusal;

use axum::http::StatusCode;
use refusal::{first_answer, is_refused};
use serde_json::json;

#[tokio::test]
async fn nothing_typed_gives_nothing_judged() {
    for period in ["day", "week", "month", "year", "all"] {
        let (status, answer) = first_answer(&format!("/api/statistics/weak?period={period}")).await;

        let empty = json!({
            "weak": 0, "learned": 0, "new": 0, "judged": false, "points": [], "count": 0, "rows": [],
        });
        let expected = json!({ "letters": empty, "combinations": empty, "words": empty });
        assert_eq!((status, answer), (StatusCode::OK, expected), "{period}");
    }
}

#[tokio::test]
async fn a_wrong_wish_is_refused_with_a_message() {
    for wish in ["", "?period=decade", "?period=month&of=tests"] {
        let address = format!("/api/statistics/weak{wish}");
        assert!(is_refused(&address).await, "{wish}");
    }
}
