//! The trainer at a port.

use async_trait::async_trait;

use crate::core::domain::running_trainer_value_object::RunningTrainerValueObject;

/// Asks the trainer about itself.
#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait RunningTrainerService: Send + Sync + std::fmt::Debug {
    /// The trainer that answers at the port; nothing when none does.
    async fn find(&self, port: u16) -> Option<RunningTrainerValueObject>;
}
