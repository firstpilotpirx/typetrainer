//! `GET /api/tests/{id}/review`: before the end and after it.

#[cfg(test)]
#[path = "support/typed_test.rs"]
mod typed_test;

use std::sync::Arc;

use axum::http::StatusCode;
use serde_json::{Value, json};
use typed_test::{send, trainer, until_the_end};

#[tokio::test]
async fn a_review_exists_from_the_end_of_the_test_on() {
    let router = trainer(&Arc::default()).await;

    let (before, _) = until_the_end(&router, "review").await;
    let (after, review) = send(&router, "review", Value::Null).await;

    assert_eq!((before, after), (StatusCode::NOT_FOUND, StatusCode::OK));
    assert_eq!(
        review["text"],
        json!([{ "letters": "tt", "mark": "right" }])
    );
    assert_eq!(review["seconds"], json!(60));
}
