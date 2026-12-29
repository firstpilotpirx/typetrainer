//! Settings files on disk.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use super::settings_text_to_domain_mapper::SettingsTextToDomainMapper;
use crate::core::application::settings_error::SettingsError;
use crate::core::application::settings_repository::SettingsRepository;
use crate::core::domain::trainer_settings_value_object::TrainerSettingsValueObject;

/// Reads YAML settings files; never writes one.
#[derive(Debug)]
pub(crate) struct FilesystemSettingsRepository {
    home: PathBuf,
}

impl FilesystemSettingsRepository {
    /// The settings files of the user with this home folder.
    pub(crate) const fn new(home: PathBuf) -> Self {
        Self { home }
    }
}

impl SettingsRepository for FilesystemSettingsRepository {
    fn find(&self, file: &Path) -> Result<Option<TrainerSettingsValueObject>, SettingsError> {
        let text = match std::fs::read_to_string(file) {
            Ok(text) => text,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
            Err(error) => {
                return Err(SettingsError::Unreadable {
                    file: file.to_path_buf(),
                    reason: error.to_string(),
                });
            }
        };
        SettingsTextToDomainMapper::new(file, &self.home, &text)
            .settings()
            .map(Some)
    }
}

#[cfg(test)]
#[path = "filesystem_settings_repository_test.rs"]
mod filesystem_settings_repository_test;
