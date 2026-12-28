//! Why there is no word list.

/// A word list of the user that cannot be used.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum WordListError {
    #[error(
        "the word list {file} cannot be read: {reason}; set words_file to a text file with one word per line"
    )]
    Unreadable { file: String, reason: String },
    #[error(
        "the word list {file} holds no word; set words_file to a text file with one word per line"
    )]
    Empty { file: String },
}

#[cfg(test)]
#[path = "word_list_error_test.rs"]
mod word_list_error_test;
