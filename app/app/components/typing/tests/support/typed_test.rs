//! A trainer in memory and the calls about one test.

#[path = "call_json.rs"]
mod call_json;
#[path = "fake_journal_repository.rs"]
mod fake_journal_repository;
#[path = "fake_page_settings_repository.rs"]
mod fake_page_settings_repository;
#[path = "fake_random_service.rs"]
mod fake_random_service;
#[path = "fake_today_service.rs"]
mod fake_today_service;
#[path = "fake_word_list_repository.rs"]
mod fake_word_list_repository;

use std::sync::Arc;

use axum::Router;
use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use typing::{TypingConfig, TypingPorts};

use call_json::call_json;
pub(crate) use fake_journal_repository::FakeJournalRepository;
use fake_page_settings_repository::FakePageSettingsRepository;
use fake_random_service::FakeRandomService;
use fake_today_service::FakeTodayService;
use fake_word_list_repository::FakeWordListRepository;

const TEST: &str = "/api/tests/000000000000000000000000000000aa";

pub(crate) async fn trainer(journal: &Arc<FakeJournalRepository>) -> Router {
    let ports = TypingPorts {
        words: Arc::new(FakeWordListRepository(vec!["their".to_owned()])),
        journal: journal.clone(),
        random: Arc::new(FakeRandomService::default()),
        page_settings: Arc::new(FakePageSettingsRepository::default()),
        today: Arc::new(FakeTodayService::default()),
    };
    TypingConfig::connect(ports).await.unwrap()
}

/// Sends a call about the test: its last part and its body; the results are read without one.
pub(crate) async fn send(router: &Router, call: &str, body: Value) -> (StatusCode, Value) {
    let method = if body.is_null() {
        Method::GET
    } else {
        Method::POST
    };
    call_json(router, method, &format!("{TEST}/{call}"), body.to_string()).await
}

/// What a call about the test answers before its end, and the results of the end.
pub(crate) async fn until_the_end(router: &Router, call: &str) -> (StatusCode, Value) {
    send(router, "keys", first_keys(&[0, 1])).await;
    let (before, _) = send(router, call, Value::Null).await;
    let end = json!({ "ended": "time", "elapsed_ms": 60_000 });
    let (_, results) = send(router, "finish", end).await;
    (before, results)
}

/// The first batch of a test: right presses of `t`, one per number.
pub(crate) fn first_keys(numbers: &[u32]) -> Value {
    let keys: Vec<Value> = numbers
        .iter()
        .map(|seq| {
            json!({
                "seq": seq, "kind": "press", "at_ms": seq * 100, "expected": "t", "typed": "t",
                "word": 0, "position": seq, "correction": false,
            })
        })
        .collect();
    let start = json!({
        "seconds": 60, "words": ["their"], "started_at": "2026-01-31T09:30:00+01:00",
    });
    json!({ "start": start, "keys": keys })
}
