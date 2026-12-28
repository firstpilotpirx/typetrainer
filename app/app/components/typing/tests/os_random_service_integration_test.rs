//! Random numbers of the operating system through the running component.

#[cfg(test)]
#[path = "support/call_json.rs"]
mod call_json;
#[cfg(test)]
#[path = "support/fake_journal_repository.rs"]
mod fake_journal_repository;

use std::sync::Arc;

use axum::http::Method;
use call_json::call_json;
use fake_journal_repository::FakeJournalRepository;
use typing::TypingConfig;

#[tokio::test]
async fn two_tests_have_other_ids_and_words() {
    let config = TypingConfig {
        words_file: None,
        journal: Arc::new(FakeJournalRepository::default()),
    };
    let router = config.build().await.unwrap();
    let body = || r#"{"seconds":60}"#.to_owned();

    let (_, first) = call_json(&router, Method::POST, "/api/tests", body()).await;
    let (_, second) = call_json(&router, Method::POST, "/api/tests", body()).await;

    assert_ne!(first["id"], second["id"]);
    assert_ne!(first["words"], second["words"]);
}
