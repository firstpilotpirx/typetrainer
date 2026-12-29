//! Why a test cannot end.

use super::journal_error::JournalError;

/// The end of a test cannot be recorded.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub(crate) enum FinishTestError {
    #[error("no such test was typed")]
    UnknownTest,
    #[error(transparent)]
    Journal(#[from] JournalError),
}

#[cfg(test)]
#[path = "finish_test_error_test.rs"]
mod finish_test_error_test;
