use super::FinishTestError;
use crate::core::application::journal_error::JournalError;

#[test]
fn the_error_names_the_missing_test_or_its_cause() {
    let journal = JournalError {
        folder: "journal".to_owned(),
        reason: "no access".to_owned(),
    };

    assert!(FinishTestError::UnknownTest.to_string().contains("test"));
    assert_eq!(
        FinishTestError::from(journal.clone()).to_string(),
        journal.to_string()
    );
}
