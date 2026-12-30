//! Why no statistics were printed.

use std::io;

use crate::core::application::journal_error::JournalError;

/// The journal cannot be read or the text cannot be written.
#[derive(Debug, thiserror::Error)]
pub enum StatsError {
    #[error(transparent)]
    Journal(#[from] JournalError),
    #[error("the statistics cannot be printed: {0}")]
    Output(#[from] io::Error),
}

#[cfg(test)]
#[path = "stats_error_test.rs"]
mod stats_error_test;
