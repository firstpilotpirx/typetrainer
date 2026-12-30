//! `GET /api/statistics/spot` with a new journal and with wrong wishes.

#[cfg(test)]
#[path = "support/refusal.rs"]
mod refusal;

use axum::http::StatusCode;
use refusal::{first_answer, is_refused};
use serde_json::json;

const MONTH: &str = "/api/statistics/spot?period=month&of=tests";

#[tokio::test]
async fn a_spot_nobody_typed_has_no_numbers() {
    for spot in ["letters&name=r", "words&name=no-word", "combinations&name="] {
        let (status, answer) = first_answer(&format!("{MONTH}&what={spot}")).await;

        assert_eq!(status, StatusCode::OK, "{spot}: {answer}");
        assert_eq!(answer, json!({ "points": [] }));
    }
}

#[tokio::test]
async fn a_wrong_wish_is_refused_with_a_message() {
    for wish in ["", "&what=letters", "&name=r", "&what=symbols&name=r"] {
        assert!(is_refused(&format!("{MONTH}{wish}")).await, "{wish}");
    }
}
