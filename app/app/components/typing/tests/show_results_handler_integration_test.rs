//! `GET /api/tests/{id}/results`: before the end, after it and after a new start.

#[cfg(test)]
#[path = "support/typed_test.rs"]
mod typed_test;

use std::sync::Arc;

use axum::http::StatusCode;
use serde_json::{Value, json};
use typed_test::{FakeJournalRepository, first_keys, send, trainer};

#[tokio::test]
async fn results_exist_from_the_end_of_the_test_on() {
    let journal = Arc::<FakeJournalRepository>::default();
    let router = trainer(&journal).await;

    send(&router, "keys", first_keys(&[0, 1])).await;
    let (before, _) = send(&router, "results", Value::Null).await;
    let end = json!({ "ended": "time", "elapsed_ms": 60_000 });
    let (_, given) = send(&router, "finish", end).await;
    let (after, shown) = send(&router, "results", Value::Null).await;

    assert_eq!(before, StatusCode::NOT_FOUND);
    assert_eq!(after, StatusCode::OK);
    assert_eq!(shown, given);
    let restarted = trainer(&journal).await;
    let (_, remembered) = send(&restarted, "results", Value::Null).await;
    assert_eq!(remembered, given);
}
