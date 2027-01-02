//! Tells how the permanent run is.

use super::permanent_run_error::PermanentRunError;
use super::permanent_run_ports::PermanentRunPorts;
use crate::core::domain::permanent_run_state_enum::PermanentRunStateEnum;

/// Looks at the permanent run and changes nothing.
#[derive(Debug)]
pub(crate) struct ShowPermanentRunUseCase {
    ports: PermanentRunPorts,
}

impl ShowPermanentRunUseCase {
    pub(crate) const fn new(ports: PermanentRunPorts) -> Self {
        Self { ports }
    }

    /// The state now. `port` is the one of the settings; the trainer may still run at an older one.
    pub(crate) async fn execute(
        &self,
        port: u16,
    ) -> Result<PermanentRunStateEnum, PermanentRunError> {
        if !self.ports.job.is_supported() || !self.ports.job.is_on()? {
            return Ok(PermanentRunStateEnum::Off);
        }
        let port = self.ports.running_port(port);
        let failed_update = self.ports.failed_updates.find()?;
        let trainer = self.ports.trainers.find(port).await;
        Ok(match trainer {
            Some(trainer) => PermanentRunStateEnum::On {
                version: trainer.version,
                port,
                failed_update,
            },
            None => PermanentRunStateEnum::Silent {
                port,
                last_lines: self.ports.log.last_lines(),
                failed_update,
            },
        })
    }
}

#[cfg(test)]
#[path = "show_permanent_run_use_case_test.rs"]
mod show_permanent_run_use_case_test;
