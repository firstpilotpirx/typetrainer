use super::RecordKeysError;
use crate::core::application::journal_error::JournalError;

#[test]
fn the_error_says_what_is_missing_or_its_cause() {
    let journal = JournalError {
        folder: "journal".to_owned(),
        reason: "no access".to_owned(),
    };

    assert!(RecordKeysError::NoStart.to_string().contains("start"));
    assert_eq!(
        RecordKeysError::from(journal.clone()).to_string(),
        journal.to_string()
    );
}
