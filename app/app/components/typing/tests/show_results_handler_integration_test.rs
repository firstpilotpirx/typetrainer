//! `GET /api/tests/{id}/results`: before the end, after it and after a new start.

#[cfg(test)]
#[path = "support/typed_test.rs"]
mod typed_test;

use std::sync::Arc;

use axum::http::StatusCode;
use serde_json::Value;
use typed_test::{FakeJournalRepository, send, trainer, until_the_end};

#[tokio::test]
async fn results_exist_from_the_end_of_the_test_on() {
    let journal = Arc::<FakeJournalRepository>::default();
    let router = trainer(&journal).await;

    let (before, given) = until_the_end(&router, "results").await;
    let (after, shown) = send(&router, "results", Value::Null).await;

    assert_eq!(before, StatusCode::NOT_FOUND);
    assert_eq!(after, StatusCode::OK);
    assert_eq!(shown, given);
    let restarted = trainer(&journal).await;
    let (_, remembered) = send(&restarted, "results", Value::Null).await;
    assert_eq!(remembered, given);
}
