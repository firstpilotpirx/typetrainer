//! Why the settings of a start were refused.

use std::path::PathBuf;

use crate::core::domain::setting_name_enum::SettingNameEnum;
use crate::core::domain::source_place_value_object::SourcePlaceValueObject;

/// What is wrong with a settings file.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub(crate) enum SettingsError {
    #[error("the settings file {file} does not exist", file = .file.display())]
    Missing { file: PathBuf },
    #[error("the settings file {file} cannot be read: {reason}", file = .file.display())]
    Unreadable { file: PathBuf, reason: String },
    #[error("{file}:{line}: {reason}", file = .file.display(), line = .place.line)]
    Broken {
        file: PathBuf,
        place: SourcePlaceValueObject,
        reason: String,
    },
    #[error("{file}:{line}: unknown setting {name}", file = .file.display(), line = .place.line)]
    Unknown {
        file: PathBuf,
        place: SourcePlaceValueObject,
        name: String,
    },
    #[error("{file}:{line}: {name}: {allowed}", file = .file.display(), line = .place.line, name = .setting.name(), allowed = .setting.allowed())]
    Wrong {
        file: PathBuf,
        place: SourcePlaceValueObject,
        setting: SettingNameEnum,
    },
}

#[cfg(test)]
#[path = "settings_error_test.rs"]
mod settings_error_test;
