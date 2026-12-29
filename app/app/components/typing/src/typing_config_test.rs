use std::path::PathBuf;

use super::TypingConfig;
use crate::core::application::start_typing_error::StartTypingError;

#[tokio::test]
async fn a_journal_that_cannot_be_used_stops_the_start() {
    let config = TypingConfig {
        words_file: None,
        journal_folder: PathBuf::from("Cargo.toml/journal"),
    };

    let error = config.build().await.unwrap_err();

    assert!(matches!(error, StartTypingError::Journal(_)), "{error}");
}

#[tokio::test]
async fn a_word_list_that_cannot_be_read_stops_the_start() {
    let config = TypingConfig {
        words_file: Some(PathBuf::from("no-such-folder/words.txt")),
        journal_folder: PathBuf::from("Cargo.toml/journal"),
    };

    let error = config.build().await.unwrap_err();

    assert!(matches!(error, StartTypingError::WordList(_)), "{error}");
}
