use std::path::PathBuf;

use super::FilesystemWordListRepository;
use crate::core::application::word_list_error::WordListError;
use crate::core::application::word_list_repository::WordListRepository as _;

#[tokio::test]
async fn a_missing_file_is_named_with_the_reason() {
    let missing = PathBuf::from("no-such-folder/words.txt");

    let error = FilesystemWordListRepository::new(missing)
        .load()
        .await
        .unwrap_err();

    let WordListError::Unreadable { file, reason } = error else {
        panic!("{error}");
    };
    assert_eq!(file, "no-such-folder/words.txt");
    assert_ne!(reason, "");
}
