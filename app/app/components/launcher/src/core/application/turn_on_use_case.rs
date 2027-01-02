//! Turns the permanent run on.

use super::permanent_run_error::PermanentRunError;
use super::permanent_run_ports::PermanentRunPorts;
use super::program_replacement::ProgramReplacement;
use crate::core::domain::port_use_enum::PortUseEnum;

/// Lets this version run all the time; while another one does, it takes its place.
#[derive(Debug)]
pub(crate) struct TurnOnUseCase {
    ports: PermanentRunPorts,
    version: String,
}

impl TurnOnUseCase {
    pub(crate) const fn new(ports: PermanentRunPorts, version: String) -> Self {
        Self { ports, version }
    }

    /// Starts the trainer at the port of the settings.
    pub(crate) async fn execute(&self, port: u16) -> Result<(), PermanentRunError> {
        if !self.ports.job.is_supported() {
            return Err(PermanentRunError::NeedsMacos);
        }
        let on = self.ports.job.is_on()?;
        let own = on && self.ports.log.port() == Some(port);
        match self.ports.port_uses.probe(port).await {
            PortUseEnum::Trainer if !own => return Err(PermanentRunError::TrainerRuns { port }),
            PortUseEnum::OtherProgram => return Err(PermanentRunError::PortTaken { port }),
            PortUseEnum::Trainer | PortUseEnum::Free => {}
        }
        ProgramReplacement::new(self.ports.clone(), self.version.clone())
            .execute(port, on)
            .await
    }
}

#[cfg(test)]
#[path = "turn_on_use_case_test.rs"]
mod turn_on_use_case_test;
