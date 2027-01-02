//! Turns the permanent run off.

use super::permanent_run_error::PermanentRunError;
use super::permanent_run_ports::PermanentRunPorts;

/// Ends the permanent run; the journal and the settings stay.
#[derive(Debug)]
pub(crate) struct TurnOffUseCase {
    ports: PermanentRunPorts,
}

impl TurnOffUseCase {
    pub(crate) const fn new(ports: PermanentRunPorts) -> Self {
        Self { ports }
    }

    /// Stops the trainer and deletes its files; without a permanent run nothing is left to do.
    pub(crate) async fn execute(&self) -> Result<(), PermanentRunError> {
        if !self.ports.job.is_supported() {
            return Err(PermanentRunError::NeedsMacos);
        }
        self.ports.job.stop().await?;
        self.ports.programs.delete()
    }
}

#[cfg(test)]
#[path = "turn_off_use_case_test.rs"]
mod turn_off_use_case_test;
