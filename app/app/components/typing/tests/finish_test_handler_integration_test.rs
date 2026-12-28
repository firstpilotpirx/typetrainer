//! `POST /api/tests/{id}/finish`: a repeated end, an unknown test and an unwritten end.

#[cfg(test)]
#[path = "support/call_json.rs"]
mod call_json;
#[cfg(test)]
#[path = "support/fake_journal_repository.rs"]
mod fake_journal_repository;
#[cfg(test)]
#[path = "support/fake_random_service.rs"]
mod fake_random_service;
#[cfg(test)]
#[path = "support/fake_word_list_repository.rs"]
mod fake_word_list_repository;
#[cfg(test)]
#[path = "support/typed_test.rs"]
mod typed_test;

use std::sync::Arc;
use std::sync::atomic::Ordering;

use axum::Router;
use axum::http::{Method, StatusCode};
use call_json::call_json;
use fake_journal_repository::FakeJournalRepository;
use serde_json::{Value, json};
use typed_test::{TEST, first_keys, trainer};

#[cfg(test)]
async fn send(router: &Router, call: &str, body: Value) -> (StatusCode, Value) {
    let path = format!("{TEST}/{call}");
    call_json(router, Method::POST, &path, body.to_string()).await
}

#[tokio::test]
async fn a_test_ends_once_and_takes_no_more_keys() {
    let journal = Arc::new(FakeJournalRepository::default());
    let router = trainer(&journal).await;
    send(&router, "keys", first_keys(&[0, 1])).await;

    let end = json!({ "ended": "stopped", "elapsed_ms": 6_000 });
    let (status, first) = send(&router, "finish", end).await;
    let (late, _) = send(&router, "keys", first_keys(&[2])).await;
    let again = json!({ "ended": "time", "elapsed_ms": 60_000 });
    let (repeated, second) = send(&router, "finish", again).await;

    assert_eq!((status, repeated), (StatusCode::OK, StatusCode::OK));
    assert_eq!(late, StatusCode::NO_CONTENT);
    assert_eq!(first, second);
    assert_eq!(first["speed"], json!(4.0));
    assert_eq!(
        first["speed_by_time"][1],
        json!({ "second": 6, "speed": 0.0 })
    );
    assert_eq!(journal.records.lock().unwrap().len(), 4);
}

#[tokio::test]
async fn a_test_without_a_key_cannot_end() {
    let router = trainer(&Arc::default()).await;
    let end = json!({ "ended": "time", "elapsed_ms": 60_000 });

    let (unknown, answer) = send(&router, "finish", end).await;
    let (wrong, _) = send(&router, "finish", json!({ "ended": "later" })).await;

    assert_eq!(unknown, StatusCode::NOT_FOUND, "{answer}");
    assert_eq!(wrong, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn an_end_that_was_not_written_can_be_sent_again() {
    let journal = Arc::new(FakeJournalRepository::default());
    let router = trainer(&journal).await;
    send(&router, "keys", first_keys(&[0])).await;
    let end = json!({ "ended": "time", "elapsed_ms": 60_000 });

    journal.closed.store(true, Ordering::Relaxed);
    let (refused, _) = send(&router, "finish", end.clone()).await;
    journal.closed.store(false, Ordering::Relaxed);
    let (taken, _) = send(&router, "finish", end).await;

    assert_eq!(refused, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(taken, StatusCode::OK);
}
