//! Why the typing tests cannot be offered.

use super::journal_error::JournalError;
use super::word_list_error::WordListError;

/// What stops the trainer at its start.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum StartTypingError {
    #[error(transparent)]
    WordList(#[from] WordListError),
    #[error(transparent)]
    Journal(#[from] JournalError),
}

#[cfg(test)]
#[path = "start_typing_error_test.rs"]
mod start_typing_error_test;
