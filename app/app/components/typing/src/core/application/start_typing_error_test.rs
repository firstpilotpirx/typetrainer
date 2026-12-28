use super::StartTypingError;
use crate::core::application::journal_error::JournalError;
use crate::core::application::word_list_error::WordListError;

#[test]
fn the_error_reads_as_its_cause() {
    let words = WordListError::Empty {
        file: "words.txt".to_owned(),
    };
    let journal = JournalError {
        folder: "journal".to_owned(),
        reason: "no access".to_owned(),
    };

    assert_eq!(
        StartTypingError::from(words.clone()).to_string(),
        words.to_string()
    );
    assert_eq!(
        StartTypingError::from(journal.clone()).to_string(),
        journal.to_string()
    );
}
