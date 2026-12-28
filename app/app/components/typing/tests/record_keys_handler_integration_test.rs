//! `POST /api/tests/{id}/keys`: repeated, wrong and unwritten batches.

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
async fn send(router: &Router, body: &Value) -> StatusCode {
    let path = format!("{TEST}/keys");
    let (status, answer) = call_json(router, Method::POST, &path, body.to_string()).await;
    let told = answer["message"]
        .as_str()
        .is_some_and(|text| !text.is_empty());
    assert_ne!(status == StatusCode::NO_CONTENT, told, "{status} {answer}");
    status
}

#[tokio::test]
async fn every_key_is_recorded_once() {
    let journal = Arc::new(FakeJournalRepository::default());
    let router = trainer(&journal).await;

    for numbers in [vec![0, 1], vec![0, 1], vec![1, 2]] {
        let status = send(&router, &first_keys(&numbers)).await;
        assert_eq!(status, StatusCode::NO_CONTENT);
    }

    assert_eq!(journal.records.lock().unwrap().len(), 4);
}

#[tokio::test]
async fn a_wrong_batch_is_refused_and_leaves_no_trace() {
    let journal = Arc::new(FakeJournalRepository::default());
    let router = trainer(&journal).await;
    let with = |field: &str, value: Value| {
        let mut body = first_keys(&[0]);
        body["keys"][0][field] = value;
        body
    };
    let mut no_start = first_keys(&[0]);
    no_start["start"] = Value::Null;
    let mut no_time_zone = first_keys(&[0]);
    no_time_zone["start"]["started_at"] = json!("2026-01-31T09:30:00");

    for body in [
        first_keys(&[1, 0]),
        with("kind", json!("hold")),
        with("expected", json!("th")),
        with("typed", json!("Enter")),
        with("at_ms", json!(-1)),
        no_start,
        no_time_zone,
        json!({}),
    ] {
        assert_eq!(
            send(&router, &body).await,
            StatusCode::BAD_REQUEST,
            "{body}"
        );
    }

    assert!(journal.records.lock().unwrap().is_empty());
}

#[tokio::test]
async fn keys_that_were_not_written_are_taken_the_next_time() {
    let journal = Arc::new(FakeJournalRepository::default());
    let router = trainer(&journal).await;

    journal.closed.store(true, Ordering::Relaxed);
    let refused = send(&router, &first_keys(&[0])).await;
    journal.closed.store(false, Ordering::Relaxed);
    let taken = send(&router, &first_keys(&[0, 1])).await;

    assert_eq!(refused, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(taken, StatusCode::NO_CONTENT);
    assert_eq!(journal.records.lock().unwrap().len(), 3);
}
