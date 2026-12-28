//! A trainer in memory and the bodies of its calls.

use std::sync::Arc;

use axum::Router;
use serde_json::{Value, json};
use typing::{TypingConfig, TypingPorts};

use super::fake_journal_repository::FakeJournalRepository;
use super::fake_random_service::FakeRandomService;
use super::fake_word_list_repository::FakeWordListRepository;

pub(crate) const TEST: &str = "/api/tests/000000000000000000000000000000aa";

pub(crate) async fn trainer(journal: &Arc<FakeJournalRepository>) -> Router {
    let ports = TypingPorts {
        words: Arc::new(FakeWordListRepository(vec!["their".to_owned()])),
        journal: journal.clone(),
        random: Arc::new(FakeRandomService::default()),
    };
    TypingConfig::connect(ports).await.unwrap()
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
