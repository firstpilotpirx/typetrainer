//! `typetrainer service status`: how the permanent run is.

use std::io::{self, Write};

use super::permanent_run_terminal_config::PermanentRunTerminalConfig;
use crate::adapters::primary::serving::cli::serve_command::{FAILED, print};
use crate::core::application::show_permanent_run_use_case::ShowPermanentRunUseCase;
use crate::core::domain::failed_update_value_object::FailedUpdateValueObject;
use crate::core::domain::permanent_run_state_enum::PermanentRunStateEnum;
use crate::core::domain::port_value_object::PortValueObject;

/// Shows the version, the link and the last failed update; changes nothing.
#[derive(Debug)]
pub struct ShowPermanentRunCommand {
    pub(crate) terminal: PermanentRunTerminalConfig,
    pub(crate) use_case: ShowPermanentRunUseCase,
}

impl ShowPermanentRunCommand {
    /// Prints the state and gives the exit code: a trainer that should run and is silent is an
    /// error.
    pub async fn run(&self, out: &mut dyn Write, err: &mut dyn Write) -> u8 {
        // WHY: Broken settings must not hide the state: the trainer may run since before they
        // were broken, and its port is known from its start.
        let port = self
            .terminal
            .port(&mut io::sink())
            .unwrap_or_else(|_| PortValueObject::DEFAULT.number());
        let texts = &self.terminal.texts;
        match self.use_case.execute(port).await {
            Ok(PermanentRunStateEnum::Off) => PermanentRunTerminalConfig::done(out, &texts.off()),
            Ok(PermanentRunStateEnum::On {
                version,
                port,
                failed_update,
            }) => {
                let text = texts.running(&version, port) + &self.failed(failed_update.as_ref());
                PermanentRunTerminalConfig::done(out, &text)
            }
            Ok(PermanentRunStateEnum::Silent {
                port,
                last_lines,
                failed_update,
            }) => {
                let text = texts.silent(port, &last_lines) + &self.failed(failed_update.as_ref());
                print(err, &text);
                FAILED
            }
            Err(error) => self.terminal.failed(err, &error),
        }
    }

    fn failed(&self, update: Option<&FailedUpdateValueObject>) -> String {
        update.map_or_else(String::new, |failed| {
            self.terminal.texts.failed_update(failed)
        })
    }
}

#[cfg(test)]
#[path = "show_permanent_run_command_test.rs"]
mod show_permanent_run_command_test;
