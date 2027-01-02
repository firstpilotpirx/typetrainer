//! Puts this program in the place of the one that runs.

use std::time::Duration;

use jiff::SignedDuration;

use super::permanent_run_error::PermanentRunError;
use super::permanent_run_ports::PermanentRunPorts;

/// A trainer that reads a long journal answers later than an empty one.
const LONGEST_START: SignedDuration = SignedDuration::from_secs(15);
const NEXT_LOOK: Duration = Duration::from_millis(250);

/// Installs and starts this version; one that does not answer is taken back.
#[derive(Debug)]
pub(crate) struct ProgramReplacement {
    ports: PermanentRunPorts,
    version: String,
}

impl ProgramReplacement {
    pub(crate) const fn new(ports: PermanentRunPorts, version: String) -> Self {
        Self { ports, version }
    }

    /// Ends well when this version answers at the port. Else the permanent run is as before: `on`
    /// with the previous program, or off.
    pub(crate) async fn execute(&self, port: u16, on: bool) -> Result<(), PermanentRunError> {
        self.ports.programs.install()?;
        let Err(last_lines) = self.start(port).await else {
            return self.ports.failed_updates.delete();
        };
        if on {
            return Err(self.take_back(port, last_lines).await);
        }
        self.ports.job.stop().await?;
        self.ports.programs.delete()?;
        Err(PermanentRunError::NotStarted { last_lines })
    }

    /// Starts the installed program; a failure gives the lines that tell why.
    async fn start(&self, port: u16) -> Result<(), Vec<String>> {
        self.restart()
            .await
            .map_err(|error| vec![error.to_string()])?;
        if self.answering(port, Some(&self.version)).await.is_some() {
            return Ok(());
        }
        let mut last_lines = self.ports.log.last_lines();
        if last_lines.is_empty() {
            let seconds = LONGEST_START.as_secs();
            last_lines.push(format!("it did not answer in {seconds} seconds"));
        }
        Err(last_lines)
    }

    async fn take_back(&self, port: u16, mut last_lines: Vec<String>) -> PermanentRunError {
        let previous = match self.start_previous().await {
            Ok(()) => self.answering(port, None).await,
            Err(error) => {
                last_lines.push(error.to_string());
                None
            }
        };
        PermanentRunError::TakenBack {
            previous,
            last_lines,
        }
    }

    async fn start_previous(&self) -> Result<(), PermanentRunError> {
        self.ports.programs.take_back()?;
        self.restart().await
    }

    async fn restart(&self) -> Result<(), PermanentRunError> {
        self.ports.job.stop().await?;
        self.ports.log.empty()?;
        self.ports.job.start()
    }

    /// The version that answers at the port in time: the expected one, or any.
    async fn answering(&self, port: u16, expected: Option<&str>) -> Option<String> {
        let started = self.ports.clock.now();
        loop {
            if let Some(trainer) = self.ports.trainers.find(port).await
                && expected.is_none_or(|expected| trainer.is_of(expected))
            {
                return Some(trainer.version);
            }
            if self.ports.clock.now().duration_since(started) >= LONGEST_START {
                return None;
            }
            self.ports.clock.pause(NEXT_LOOK).await;
        }
    }
}

#[cfg(test)]
#[path = "program_replacement_test.rs"]
mod program_replacement_test;
