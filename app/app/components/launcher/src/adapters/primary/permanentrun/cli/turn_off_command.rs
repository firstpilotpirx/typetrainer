//! `typetrainer service off`: ends the permanent run.

use std::io::Write;

use super::permanent_run_terminal_config::PermanentRunTerminalConfig;
use crate::core::application::turn_off_use_case::TurnOffUseCase;

/// Stops the trainer and deletes what the permanent run installed.
#[derive(Debug)]
pub struct TurnOffCommand {
    pub(crate) terminal: PermanentRunTerminalConfig,
    pub(crate) use_case: TurnOffUseCase,
}

impl TurnOffCommand {
    /// Ends the permanent run and gives the exit code.
    pub async fn run(&self, out: &mut dyn Write, err: &mut dyn Write) -> u8 {
        match self.use_case.execute().await {
            Ok(()) => PermanentRunTerminalConfig::done(out, &self.terminal.texts.turned_off()),
            Err(error) => self.terminal.failed(err, &error),
        }
    }
}

#[cfg(test)]
#[path = "turn_off_command_test.rs"]
mod turn_off_command_test;
