use std::path::PathBuf;
use std::sync::Arc;

use super::TypingConfig;
use crate::core::application::journal_error::JournalError;
use crate::core::application::journal_repository::JournalRepository;
use crate::core::application::start_typing_error::StartTypingError;
use crate::core::domain::journal_record_enum::JournalRecordEnum;

#[derive(Debug)]
struct ClosedJournal;

fn closed() -> JournalError {
    JournalError {
        folder: "journal".to_owned(),
        reason: "no access".to_owned(),
    }
}

impl JournalRepository for ClosedJournal {
    fn replay(&self, _show: &mut dyn FnMut(JournalRecordEnum)) -> Result<(), JournalError> {
        Err(closed())
    }

    fn append(&self, _records: &[JournalRecordEnum]) -> Result<(), JournalError> {
        Err(closed())
    }
}

#[tokio::test]
async fn a_journal_that_cannot_be_read_stops_the_start() {
    let config = TypingConfig {
        words_file: None,
        journal: Arc::new(ClosedJournal),
    };

    assert_eq!(
        config.build().await.unwrap_err(),
        StartTypingError::Journal(closed())
    );
}

#[tokio::test]
async fn a_word_list_that_cannot_be_read_stops_the_start() {
    let config = TypingConfig {
        words_file: Some(PathBuf::from("no-such-folder/words.txt")),
        journal: Arc::new(ClosedJournal),
    };

    let error = config.build().await.unwrap_err();

    assert!(matches!(error, StartTypingError::WordList(_)), "{error}");
}
