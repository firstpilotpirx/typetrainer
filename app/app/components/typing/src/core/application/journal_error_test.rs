use super::JournalError;

#[test]
fn the_error_names_the_folder_and_the_setting() {
    let error = JournalError {
        folder: "journal".to_owned(),
        reason: "no access".to_owned(),
    };

    assert_eq!(
        error.to_string(),
        "the journal in journal cannot be used: no access; set journal_folder to another folder"
    );
}
