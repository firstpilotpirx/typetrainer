//! Why the journal cannot be used.

/// The journal cannot be read.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("the journal in {folder} cannot be read: {reason}; set journal_folder to another folder")]
pub struct JournalError {
    pub folder: String,
    pub reason: String,
}

#[cfg(test)]
#[path = "journal_error_test.rs"]
mod journal_error_test;
