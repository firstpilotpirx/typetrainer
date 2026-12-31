//! Why practice got no further line.

use super::journal_error::JournalError;
use super::random_error::RandomError;

/// There is no next line.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub(crate) enum AddLineError {
    #[error("no such test is being typed")]
    UnknownTest,
    #[error("only practice of mistakes gets more lines")]
    NoSteps,
    #[error("have is more than the {lines} lines of this practice")]
    TooMany { lines: usize },
    #[error(transparent)]
    Random(#[from] RandomError),
    #[error(transparent)]
    Journal(#[from] JournalError),
}

#[cfg(test)]
#[path = "add_line_error_test.rs"]
mod add_line_error_test;
