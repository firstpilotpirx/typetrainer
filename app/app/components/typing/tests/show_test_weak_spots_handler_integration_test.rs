//! `GET /api/tests/{id}/weak-spots`: before the end, after it and without the journal.

#[cfg(test)]
#[path = "support/typed_test.rs"]
mod typed_test;

use std::sync::Arc;
use std::sync::atomic::Ordering;

use axum::http::StatusCode;
use serde_json::{Value, json};
use typed_test::{FakeJournalRepository, first_keys, send, trainer};

#[tokio::test]
async fn a_finished_test_has_weak_spots_while_the_journal_can_be_read() {
    let journal = Arc::<FakeJournalRepository>::default();
    let router = trainer(&journal).await;
    let mut keys = first_keys(&[0, 1]);
    keys["keys"][1]["typed"] = json!("g");
    send(&router, "keys", keys).await;

    let (before, _) = send(&router, "weak-spots", Value::Null).await;
    let end = json!({ "ended": "time", "elapsed_ms": 60_000 });
    send(&router, "finish", end).await;
    let (after, report) = send(&router, "weak-spots", Value::Null).await;
    journal.closed.store(true, Ordering::Relaxed);
    let (closed, answer) = send(&router, "weak-spots", Value::Null).await;

    assert_eq!(before, StatusCode::NOT_FOUND);
    assert_eq!(after, StatusCode::OK);
    let h = json!({ "name": "h", "what": "letters", "group": "all", "right": 0 });
    assert_eq!(report["letters"], json!({ "state": "found", "spots": [h] }));
    assert_eq!(closed, StatusCode::INTERNAL_SERVER_ERROR);
    assert!(answer["message"].as_str().unwrap().contains("closed"));
}
