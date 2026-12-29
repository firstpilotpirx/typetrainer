//! Why keys were not recorded.

use super::journal_error::JournalError;

/// The keys cannot be recorded.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub(crate) enum RecordKeysError {
    #[error("start is needed with the first keys of a test")]
    NoStart,
    #[error(transparent)]
    Journal(#[from] JournalError),
}

#[cfg(test)]
#[path = "record_keys_error_test.rs"]
mod record_keys_error_test;
