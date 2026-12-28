//! Word list files of the user.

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
use serde_json::Value;
use typing::TypingConfig;

#[cfg(test)]
async fn first_words(text: &[u8], count: usize) -> Result<Vec<Value>, String> {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("words.txt");
    std::fs::write(&file, text).unwrap();
    let config = TypingConfig {
        words_file: Some(file),
        journal: Arc::new(FakeJournalRepository::default()),
    };
    let router = config.build().await.map_err(|error| error.to_string())?;
    let (_, answer) = call_json(
        &router,
        Method::POST,
        "/api/tests",
        r#"{"seconds":60}"#.to_owned(),
    )
    .await;
    Ok(answer["words"].as_array().unwrap()[..count].to_vec())
}

#[tokio::test]
async fn a_file_of_another_system_is_read_the_same() {
    let mut words = first_words("\u{feff}caf\u{e9}\r\n\r\nits \r\n".as_bytes(), 2)
        .await
        .unwrap();

    words.sort_by_key(ToString::to_string);
    assert_eq!(words, ["caf\u{e9}", "its"]);
}

#[tokio::test]
async fn a_file_that_is_no_text_is_refused() {
    let error = first_words(&[0xff, 0xfe, 0x00], 1).await.unwrap_err();

    assert!(
        error.contains("words.txt") && error.contains("words_file"),
        "{error}"
    );
}
