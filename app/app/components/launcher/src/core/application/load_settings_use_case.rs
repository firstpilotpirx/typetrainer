//! Chooses the settings of a start.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::settings_error::SettingsError;
use super::settings_repository::SettingsRepository;
use crate::core::domain::trainer_settings_value_object::TrainerSettingsValueObject;

/// Reads the settings of one start.
pub(crate) struct LoadSettingsUseCase {
    repository: Arc<dyn SettingsRepository>,
    usual_file: PathBuf,
    defaults: TrainerSettingsValueObject,
}

impl LoadSettingsUseCase {
    pub(crate) fn new(
        repository: Arc<dyn SettingsRepository>,
        usual_file: PathBuf,
        defaults: TrainerSettingsValueObject,
    ) -> Self {
        Self {
            repository,
            usual_file,
            defaults,
        }
    }

    /// The file a start reads: the named one, or the usual one.
    pub(crate) fn file<'a>(&'a self, named: Option<&'a Path>) -> &'a Path {
        named.unwrap_or(&self.usual_file)
    }

    /// The settings of the named file only; without a name those of the usual file, or the
    /// defaults when it does not exist.
    pub(crate) fn execute(
        &self,
        named: Option<&Path>,
    ) -> Result<TrainerSettingsValueObject, SettingsError> {
        match (self.repository.find(self.file(named))?, named) {
            (Some(settings), _) => Ok(settings),
            (None, None) => Ok(self.defaults.clone()),
            (None, Some(file)) => Err(SettingsError::Missing {
                file: file.to_path_buf(),
            }),
        }
    }
}

#[cfg(test)]
#[path = "load_settings_use_case_test.rs"]
mod load_settings_use_case_test;
