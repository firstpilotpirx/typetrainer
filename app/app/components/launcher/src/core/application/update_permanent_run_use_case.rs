//! Moves the permanent run to this version.

use std::time::Duration;

use jiff::SignedDuration;

use super::permanent_run_error::PermanentRunError;
use super::permanent_run_ports::PermanentRunPorts;
use super::program_replacement::ProgramReplacement;
use crate::core::domain::failed_update_value_object::FailedUpdateValueObject;
use crate::core::domain::port_use_enum::PortUseEnum;

/// The page brings its keys to the new version, so a longer test loses nothing.
const LONGEST_WAIT: SignedDuration = SignedDuration::from_mins(10);
const NEXT_QUESTION: Duration = Duration::from_secs(1);

/// Replaces the running version after a release.
#[derive(Debug)]
pub(crate) struct UpdatePermanentRunUseCase {
    ports: PermanentRunPorts,
    version: String,
}

impl UpdatePermanentRunUseCase {
    pub(crate) const fn new(ports: PermanentRunPorts, version: String) -> Self {
        Self { ports, version }
    }

    /// Whether the permanent run is on, and so moved to this version at the port of the settings.
    /// `on_wait` hears once that a test is under way.
    pub(crate) async fn execute(
        &self,
        port: u16,
        on_wait: &mut dyn FnMut(),
    ) -> Result<bool, PermanentRunError> {
        if !self.ports.job.is_supported() {
            return Err(PermanentRunError::NeedsMacos);
        }
        if !self.ports.job.is_on()? {
            return Ok(false);
        }
        self.wait_for_the_end_of_a_test(port, on_wait).await;
        let replaced = self.replace(port).await;
        if let Err(PermanentRunError::TakenBack { last_lines, .. }) = &replaced {
            self.ports.failed_updates.save(&FailedUpdateValueObject {
                version: self.version.clone(),
                time: self.ports.clock.now(),
                reason: last_lines.clone(),
            })?;
        }
        replaced.map(|()| true)
    }

    async fn wait_for_the_end_of_a_test(&self, port: u16, on_wait: &mut dyn FnMut()) {
        let started = self.ports.clock.now();
        let mut told = false;
        while self.is_typing(port).await
            && self.ports.clock.now().duration_since(started) < LONGEST_WAIT
        {
            if !told {
                on_wait();
                told = true;
            }
            self.ports.clock.pause(NEXT_QUESTION).await;
        }
    }

    async fn is_typing(&self, port: u16) -> bool {
        let trainer = self.ports.trainers.find(self.ports.running_port(port));
        trainer.await.is_some_and(|trainer| trainer.typing)
    }

    /// No version could start at a port that someone else took, so the running one stays.
    async fn replace(&self, port: u16) -> Result<(), PermanentRunError> {
        let running_port = self.ports.running_port(port);
        if port != running_port && self.ports.port_uses.probe(port).await != PortUseEnum::Free {
            let running = self.ports.trainers.find(running_port).await;
            return Err(PermanentRunError::TakenBack {
                previous: running.map(|trainer| trainer.version),
                last_lines: vec![PermanentRunError::PortTaken { port }.to_string()],
            });
        }
        ProgramReplacement::new(self.ports.clone(), self.version.clone())
            .execute(port, true)
            .await
    }
}

#[cfg(test)]
#[path = "update_permanent_run_use_case_test.rs"]
mod update_permanent_run_use_case_test;
