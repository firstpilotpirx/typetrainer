//! A word list of the user: a text file with one word per line.

use std::path::PathBuf;

use async_trait::async_trait;

use crate::core::application::word_list_error::WordListError;
use crate::core::application::word_list_repository::WordListRepository;
use crate::core::domain::word_list_value_object::WordListValueObject;

/// What some editors write at the start of a text file.
const BYTE_ORDER_MARK: char = '\u{feff}';

/// Reads the words from a file.
#[derive(Debug)]
pub(crate) struct FilesystemWordListRepository {
    file: PathBuf,
}

impl FilesystemWordListRepository {
    pub(crate) fn new(file: PathBuf) -> Self {
        Self { file }
    }
}

#[async_trait]
impl WordListRepository for FilesystemWordListRepository {
    async fn load(&self) -> Result<WordListValueObject, WordListError> {
        let file = self.file.display().to_string();
        let text = match std::fs::read_to_string(&self.file) {
            Ok(text) => text,
            Err(error) => {
                let reason = error.to_string();
                return Err(WordListError::Unreadable { file, reason });
            }
        };
        let words = text.strip_prefix(BYTE_ORDER_MARK).unwrap_or(&text).lines();
        WordListValueObject::from_entries(words).ok_or(WordListError::Empty { file })
    }
}

#[cfg(test)]
#[path = "filesystem_word_list_repository_test.rs"]
mod filesystem_word_list_repository_test;
