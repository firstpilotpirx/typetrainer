//! `POST /api/tests/{id}/lines`: questions that get no line, and a line that was not written.

#[cfg(test)]
#[path = "support/typed_test.rs"]
mod typed_test;

use std::sync::{Arc, atomic::Ordering};

use axum::http::StatusCode;
use serde_json::{Value, json};
use typed_test::{FakeJournalRepository, first_keys, send, trainer};

/// The first keys of practice of "t" with one line.
#[cfg(test)]
fn first_keys_by_steps() -> Value {
    let mut body = first_keys(&[0, 1]);
    body["start"]["steps"] = json!({
        "spots": [{ "what": "letters", "name": "t" }],
        "lines": [{ "what": "letters", "name": "t", "step": "keys", "words": ["their"] }],
    });
    body
}

#[tokio::test]
async fn only_a_begun_practice_of_mistakes_gets_a_line() {
    let router = trainer(&Arc::default()).await;

    let (unknown, _) = send(&router, "lines", json!({ "have": 1 })).await;
    send(&router, "keys", first_keys(&[0])).await;
    let (normal, reason) = send(&router, "lines", json!({ "have": 1 })).await;

    assert_eq!(unknown, StatusCode::NOT_FOUND);
    assert_eq!(normal, StatusCode::BAD_REQUEST);
    let message = reason["message"].as_str().unwrap();
    assert!(message.contains("practice of mistakes"), "{message}");
}

#[tokio::test]
async fn a_finished_practice_and_a_wrong_count_get_no_line() {
    let router = trainer(&Arc::default()).await;
    send(&router, "keys", first_keys_by_steps()).await;

    for body in [json!({ "have": 2 }), json!({ "have": "1" }), json!({})] {
        let (status, _) = send(&router, "lines", body).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }
    let end = json!({ "ended": "stopped", "elapsed_ms": 6_000 });
    send(&router, "finish", end).await;
    let (finished, _) = send(&router, "lines", json!({ "have": 1 })).await;

    assert_eq!(finished, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_line_that_was_not_written_can_be_asked_for_again() {
    let journal = Arc::new(FakeJournalRepository::default());
    let router = trainer(&journal).await;
    send(&router, "keys", first_keys_by_steps()).await;

    journal.closed.store(true, Ordering::Relaxed);
    let (refused, _) = send(&router, "lines", json!({ "have": 1 })).await;
    journal.closed.store(false, Ordering::Relaxed);
    let (taken, first) = send(&router, "lines", json!({ "have": 1 })).await;
    let (_, again) = send(&router, "lines", json!({ "have": 1 })).await;

    assert_eq!(refused, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(taken, StatusCode::OK);
    assert_eq!(first, again);
    assert_eq!(first.get("last_right"), None);
    assert_eq!(journal.records.lock().unwrap().len(), 4);
}
