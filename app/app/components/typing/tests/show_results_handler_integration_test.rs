//! `GET /api/tests/{id}/results`: before the end, after it and after a new start.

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

use axum::http::{Method, StatusCode};
use call_json::call_json;
use fake_journal_repository::FakeJournalRepository;
use serde_json::json;
use typed_test::{TEST, first_keys, trainer};

#[tokio::test]
async fn results_exist_from_the_end_of_the_test_on() {
    let journal = Arc::new(FakeJournalRepository::default());
    let router = trainer(&journal).await;
    let results = format!("{TEST}/results");

    let keys = first_keys(&[0, 1]).to_string();
    call_json(&router, Method::POST, &format!("{TEST}/keys"), keys).await;
    let (before, _) = call_json(&router, Method::GET, &results, String::new()).await;
    let end = json!({ "ended": "time", "elapsed_ms": 60_000 }).to_string();
    let (_, given) = call_json(&router, Method::POST, &format!("{TEST}/finish"), end).await;
    let (after, shown) = call_json(&router, Method::GET, &results, String::new()).await;

    assert_eq!(before, StatusCode::NOT_FOUND);
    assert_eq!(after, StatusCode::OK);
    assert_eq!(shown, given);
    let restarted = trainer(&journal).await;
    let (_, remembered) = call_json(&restarted, Method::GET, &results, String::new()).await;
    assert_eq!(remembered, given);
}
