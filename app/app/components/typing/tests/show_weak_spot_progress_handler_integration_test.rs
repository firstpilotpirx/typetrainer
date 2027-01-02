//! `GET /api/statistics/weak/spot` with a new journal and with wrong wishes.

#[cfg(test)]
#[path = "support/refusal.rs"]
mod refusal;

use refusal::{is_refused, right_answer};
use serde_json::json;

const MONTH: &str = "/api/statistics/weak/spot?period=month";

#[tokio::test]
async fn a_spot_nobody_typed_has_no_points() {
    let answer = right_answer(&format!("{MONTH}&what=letters&name=r")).await;

    assert_eq!(answer, json!({ "points": [] }));
}

#[tokio::test]
async fn a_wrong_wish_is_refused_with_a_message() {
    for wish in ["", "&what=letters", "&name=r", "&what=symbols&name=r"] {
        assert!(is_refused(&format!("{MONTH}{wish}")).await, "{wish}");
    }
}
