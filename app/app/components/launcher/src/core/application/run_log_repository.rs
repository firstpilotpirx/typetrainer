//! What the trainer of the permanent run printed.

use super::permanent_run_error::PermanentRunError;

/// Reads the printed lines.
#[cfg_attr(test, mockall::automock)]
pub trait RunLogRepository: Send + Sync + std::fmt::Debug {
    /// The last lines, each one once.
    fn last_lines(&self) -> Vec<String>;

    /// The port of the last start that worked.
    fn port(&self) -> Option<u16>;

    /// Forgets every line.
    ///
    /// # Errors
    ///
    /// Fails when the file cannot be written.
    fn empty(&self) -> Result<(), PermanentRunError>;
}
