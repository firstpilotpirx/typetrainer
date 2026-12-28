//! The built-in words through the running component.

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
async fn a_long_test_of_built_in_words_needs_no_file() {
    let config = TypingConfig {
        words_file: None,
        journal: Arc::new(FakeJournalRepository::default()),
    };
    let router = config.build().await.unwrap();

    let (_, answer) = post_json(&router, "/api/tests", r#"{"seconds":120}"#.to_owned()).await;

    assert_eq!(answer["words"].as_array().unwrap().len(), 600);
}
