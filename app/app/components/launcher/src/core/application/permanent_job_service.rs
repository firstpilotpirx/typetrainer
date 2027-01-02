//! The job of the system that keeps the trainer running.

use async_trait::async_trait;

use super::permanent_run_error::PermanentRunError;

/// Lets the system run the trainer after a login and after a crash.
#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait PermanentJobService: Send + Sync + std::fmt::Debug {
    /// Whether this system can keep a program running.
    fn is_supported(&self) -> bool;

    /// Whether the system keeps the trainer running now.
    ///
    /// # Errors
    ///
    /// Fails when the system does not tell.
    fn is_on(&self) -> Result<bool, PermanentRunError>;

    /// Starts the installed program now and after every login.
    ///
    /// # Errors
    ///
    /// Fails when the system refuses the job.
    fn start(&self) -> Result<(), PermanentRunError>;

    /// Ends the job and waits until its program is gone; without a job it does nothing.
    ///
    /// # Errors
    ///
    /// Fails when the program does not end.
    async fn stop(&self) -> Result<(), PermanentRunError>;
}
