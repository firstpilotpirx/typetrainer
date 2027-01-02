//! What the commands of the permanent run share.

use std::io::Write;

use super::permanent_run_to_text_mapper::PermanentRunToTextMapper;
use crate::adapters::primary::serving::cli::load_settings_command::LoadSettingsCommand;
use crate::adapters::primary::serving::cli::serve_command::{DONE, FAILED, print};
use crate::core::application::permanent_run_error::PermanentRunError;

/// The version of the program, the settings of the user and the texts.
#[derive(Debug)]
pub(crate) struct PermanentRunTerminalConfig {
    pub(crate) version: String,
    pub(crate) settings: LoadSettingsCommand,
    pub(crate) texts: PermanentRunToTextMapper,
}

impl PermanentRunTerminalConfig {
    /// The port of the settings, or the exit code after the reason is written to `err`.
    pub(crate) fn port(&self, err: &mut dyn Write) -> Result<u16, u8> {
        self.settings.run(None, err).map(|settings| settings.port())
    }

    /// Prints the text of a command that worked.
    pub(crate) fn done(out: &mut dyn Write, text: &str) -> u8 {
        print(out, text);
        DONE
    }

    /// Prints why the command failed.
    pub(crate) fn failed(&self, err: &mut dyn Write, error: &PermanentRunError) -> u8 {
        print(err, &self.texts.error(&self.version, error));
        FAILED
    }
}

#[cfg(test)]
#[path = "permanent_run_terminal_config_test.rs"]
mod permanent_run_terminal_config_test;
