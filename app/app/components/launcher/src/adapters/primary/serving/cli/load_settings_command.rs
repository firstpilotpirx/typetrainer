//! Reads the settings of a start for the user.

use std::fmt;
use std::io::Write;
use std::path::Path;

use super::settings_error_to_text_mapper::SettingsErrorToTextMapper;
use crate::core::application::load_settings_use_case::LoadSettingsUseCase;
use crate::core::domain::trainer_settings_value_object::TrainerSettingsValueObject;

const FAILED: u8 = 1;

/// Reads the settings of a start and tells the user what is wrong with them.
pub struct LoadSettingsCommand {
    use_case: LoadSettingsUseCase,
    errors: SettingsErrorToTextMapper,
}

impl fmt::Debug for LoadSettingsCommand {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("LoadSettingsCommand")
            .finish_non_exhaustive()
    }
}

impl LoadSettingsCommand {
    pub(crate) const fn new(
        use_case: LoadSettingsUseCase,
        errors: SettingsErrorToTextMapper,
    ) -> Self {
        Self { use_case, errors }
    }

    /// The file a start reads when `file` is named, or none is.
    pub(crate) fn source<'a>(&'a self, file: Option<&'a Path>) -> &'a Path {
        self.use_case.file(file)
    }

    /// The settings of `file`, or of the usual place when none is named.
    ///
    /// # Errors
    ///
    /// The exit code of the failed start, after the reason is written to `err`.
    pub fn run(
        &self,
        file: Option<&Path>,
        err: &mut dyn Write,
    ) -> Result<TrainerSettingsValueObject, u8> {
        self.use_case.execute(file).map_err(|error| {
            // WHY: Nobody reads the reason when the stream is closed; the exit code still tells.
            let _ = err.write_all(self.errors.text(&error).as_bytes());
            FAILED
        })
    }
}

#[cfg(test)]
#[path = "load_settings_command_test.rs"]
mod load_settings_command_test;
