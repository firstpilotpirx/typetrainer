//! `typetrainer service update`: moves the permanent run to this version.

use std::io::Write;

use super::permanent_run_terminal_config::PermanentRunTerminalConfig;
use crate::adapters::primary::serving::cli::serve_command::print;
use crate::core::application::update_permanent_run_use_case::UpdatePermanentRunUseCase;

/// Replaces the running trainer, after the test under way.
#[derive(Debug)]
pub struct UpdatePermanentRunCommand {
    pub(crate) terminal: PermanentRunTerminalConfig,
    pub(crate) use_case: UpdatePermanentRunUseCase,
}

impl UpdatePermanentRunCommand {
    /// Updates the permanent run, when it is on, and gives the exit code.
    pub async fn run(&self, out: &mut dyn Write, err: &mut dyn Write) -> u8 {
        match self.terminal.port(err) {
            Ok(port) => self.update(port, out, err).await,
            Err(code) => code,
        }
    }

    async fn update(&self, port: u16, out: &mut dyn Write, err: &mut dyn Write) -> u8 {
        let texts = &self.terminal.texts;
        let waits = &mut || print(out, &texts.waiting());
        let text = match self.use_case.execute(port, waits).await {
            Ok(true) => texts.running(&self.terminal.version, port),
            Ok(false) => texts.off(),
            Err(error) => return self.terminal.failed(err, &error),
        };
        PermanentRunTerminalConfig::done(out, &text)
    }
}

#[cfg(test)]
#[path = "update_permanent_run_command_test.rs"]
mod update_permanent_run_command_test;
