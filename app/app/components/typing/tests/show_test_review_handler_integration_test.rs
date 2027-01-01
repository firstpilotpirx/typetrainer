//! `GET /api/tests/{id}/review`: before the end and after it.

#[cfg(test)]
#[path = "support/typed_test.rs"]
mod typed_test;

use std::sync::Arc;

use axum::http::StatusCode;
use serde_json::{Value, json};
use typed_test::{FakeJournalRepository, first_keys, send, trainer};

#[tokio::test]
async fn a_review_exists_from_the_end_of_the_test_on() {
    let journal = Arc::<FakeJournalRepository>::default();
    let router = trainer(&journal).await;

    send(&router, "keys", first_keys(&[0, 1])).await;
    let (before, _) = send(&router, "review", Value::Null).await;
    let end = json!({ "ended": "time", "elapsed_ms": 60_000 });
    send(&router, "finish", end).await;
    let (after, review) = send(&router, "review", Value::Null).await;

    assert_eq!((before, after), (StatusCode::NOT_FOUND, StatusCode::OK));
    assert_eq!(
        review["text"],
        json!([{ "letters": "tt", "mark": "right" }])
    );
    assert_eq!(review["seconds"], json!(60));
}
