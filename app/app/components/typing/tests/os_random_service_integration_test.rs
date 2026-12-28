//! Random numbers of the operating system through the running component.

#[cfg(test)]
#[path = "support/fake_journal_repository.rs"]
mod fake_journal_repository;
#[cfg(test)]
#[path = "support/post_json.rs"]
mod post_json;

use std::sync::Arc;

use fake_journal_repository::FakeJournalRepository;
use post_json::post_json;
use typing::TypingConfig;

#[tokio::test]
async fn two_tests_have_other_ids_and_words() {
    let config = TypingConfig {
        words_file: None,
        journal: Arc::new(FakeJournalRepository::default()),
    };
    let router = config.build().await.unwrap();
    let body = || r#"{"seconds":60}"#.to_owned();

    let (_, first) = post_json(&router, "/api/tests", body()).await;
    let (_, second) = post_json(&router, "/api/tests", body()).await;

    assert_ne!(first["id"], second["id"]);
    assert_ne!(first["words"], second["words"]);
}
