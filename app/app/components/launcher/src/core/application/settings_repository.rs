//! Where the settings come from.

use std::path::Path;

use super::settings_error::SettingsError;
use crate::core::domain::trainer_settings_value_object::TrainerSettingsValueObject;

/// The settings files of the user.
#[cfg_attr(test, mockall::automock)]
pub(crate) trait SettingsRepository: Send + Sync {
    /// The settings of a file, or nothing when the file does not exist.
    fn find(&self, file: &Path) -> Result<Option<TrainerSettingsValueObject>, SettingsError>;
}
