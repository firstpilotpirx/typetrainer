//! `typetrainer service on`: lets the trainer run all the time.

use std::io::Write;

use super::permanent_run_terminal_config::PermanentRunTerminalConfig;
use crate::core::application::turn_on_use_case::TurnOnUseCase;

/// Installs this program as the one that runs all the time.
#[derive(Debug)]
pub struct TurnOnCommand {
    pub(crate) terminal: PermanentRunTerminalConfig,
    pub(crate) use_case: TurnOnUseCase,
}

impl TurnOnCommand {
    /// Starts the trainer and gives the exit code; the link goes to `out`, a failure to `err`.
    pub async fn run(&self, out: &mut dyn Write, err: &mut dyn Write) -> u8 {
        let port = match self.terminal.port(err) {
            Ok(port) => port,
            Err(code) => return code,
        };
        if let Err(error) = self.use_case.execute(port).await {
            return self.terminal.failed(err, &error);
        }
        let text = self.terminal.texts.turned_on(&self.terminal.version, port);
        PermanentRunTerminalConfig::done(out, &text)
    }
}

#[cfg(test)]
#[path = "turn_on_command_test.rs"]
mod turn_on_command_test;
