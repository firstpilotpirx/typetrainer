//! The record of everything typed.

use super::journal_error::JournalError;
use crate::core::domain::journal_record_enum::JournalRecordEnum;

/// Holds every fact about the typed tests and only grows.
pub trait JournalRepository: Send + Sync + std::fmt::Debug {
    /// Shows every recorded fact, the oldest first.
    ///
    /// # Errors
    ///
    /// Fails when the journal cannot be used.
    fn replay(&self, show: &mut dyn FnMut(JournalRecordEnum)) -> Result<(), JournalError>;

    /// Shows the facts results are counted from, the oldest first, and changes nothing: a journal
    /// that is missing stays so and shows none.
    ///
    /// # Errors
    ///
    /// Fails when the journal cannot be read.
    fn read(&self, show: &mut dyn FnMut(JournalRecordEnum)) -> Result<(), JournalError>;

    /// Adds facts at the end, all of them or none.
    ///
    /// # Errors
    ///
    /// Fails when the journal cannot be written.
    fn append(&self, records: &[JournalRecordEnum]) -> Result<(), JournalError>;
}
