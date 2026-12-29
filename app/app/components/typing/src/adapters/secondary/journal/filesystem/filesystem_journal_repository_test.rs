use std::path::PathBuf;

use super::FilesystemJournalRepository;
use crate::core::application::journal_repository::JournalRepository as _;

#[test]
fn a_folder_that_cannot_exist_is_named_with_the_reason() {
    let journal = FilesystemJournalRepository::new(PathBuf::from("Cargo.toml/journal"));

    let read = journal.replay(&mut |_| ()).unwrap_err();
    let written = journal.append(&[]).unwrap_err();

    for error in [read, written] {
        assert_eq!(error.folder, "Cargo.toml/journal");
        assert_ne!(error.reason, "");
    }
}
