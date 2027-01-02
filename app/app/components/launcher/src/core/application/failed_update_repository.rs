//! The last update that did not work.

use super::permanent_run_error::PermanentRunError;
use crate::core::domain::failed_update_value_object::FailedUpdateValueObject;

/// Remembers a failed update until a later one works.
#[cfg_attr(test, mockall::automock)]
pub trait FailedUpdateRepository: Send + Sync + std::fmt::Debug {
    /// The failed update, if the last one failed.
    ///
    /// # Errors
    ///
    /// Fails when it cannot be read.
    fn find(&self) -> Result<Option<FailedUpdateValueObject>, PermanentRunError>;

    /// Remembers this one.
    ///
    /// # Errors
    ///
    /// Fails when it cannot be written.
    fn save(&self, failed: &FailedUpdateValueObject) -> Result<(), PermanentRunError>;

    /// Forgets it.
    ///
    /// # Errors
    ///
    /// Fails when it cannot be deleted.
    fn delete(&self) -> Result<(), PermanentRunError>;
}
