//! The program of the permanent run.

use super::permanent_run_error::PermanentRunError;

/// Holds the program that runs all the time, apart from every build.
#[cfg_attr(test, mockall::automock)]
pub trait ServiceProgramRepository: Send + Sync + std::fmt::Debug {
    /// Puts a copy of this program in place and keeps the one that was there.
    ///
    /// # Errors
    ///
    /// Fails when the copy cannot be written.
    fn install(&self) -> Result<(), PermanentRunError>;

    /// Puts the kept program back in place.
    ///
    /// # Errors
    ///
    /// Fails when none is kept.
    fn take_back(&self) -> Result<(), PermanentRunError>;

    /// Deletes every file of the permanent run.
    ///
    /// # Errors
    ///
    /// Fails when a file cannot be deleted.
    fn delete(&self) -> Result<(), PermanentRunError>;
}
