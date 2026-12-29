//! Turns the text of a settings file into settings, or tells what is wrong and where.

use std::path::{Path, PathBuf};

use serde_norway::{Error, Mapping, Value};

use super::settings_record::SettingsRecord;
use super::settings_text_to_place_mapper::SettingsTextToPlaceMapper;
use crate::core::application::settings_error::SettingsError;
use crate::core::domain::port_value_object::PortValueObject;
use crate::core::domain::setting_name_enum::SettingNameEnum;
use crate::core::domain::trainer_settings_value_object::TrainerSettingsValueObject;

const HOME_MARK: &str = "~/";

/// Reads the text of one settings file.
#[derive(Debug, Clone, Copy)]
pub(super) struct SettingsTextToDomainMapper<'a> {
    file: &'a Path,
    home: &'a Path,
    text: &'a str,
    places: SettingsTextToPlaceMapper<'a>,
}

impl<'a> SettingsTextToDomainMapper<'a> {
    pub(super) const fn new(file: &'a Path, home: &'a Path, text: &'a str) -> Self {
        Self {
            file,
            home,
            text,
            places: SettingsTextToPlaceMapper::new(text),
        }
    }

    /// The settings of the text; what it leaves out has its default.
    pub(super) fn settings(self) -> Result<TrainerSettingsValueObject, SettingsError> {
        let record = self.record()?;
        let defaults = TrainerSettingsValueObject::defaults(self.home);
        let port = self.read(record.port, SettingNameEnum::Port, |value| {
            value.as_u64().and_then(PortValueObject::from_number)
        })?;
        let network = self.read(record.network, SettingNameEnum::Network, Value::as_bool)?;
        let folder = SettingNameEnum::JournalFolder;
        let journal_folder = self.read(record.journal_folder, folder, |value| self.path(value))?;
        let words = SettingNameEnum::WordsFile;
        let words_file = self.read(record.words_file, words, |value| self.path(value))?;
        Ok(TrainerSettingsValueObject {
            port: port.unwrap_or(defaults.port),
            network: network.unwrap_or(defaults.network),
            journal_folder: journal_folder.unwrap_or(defaults.journal_folder),
            words_file: words_file.or(defaults.words_file),
        })
    }

    fn record(self) -> Result<SettingsRecord, SettingsError> {
        let value: Value =
            serde_norway::from_str(self.text).map_err(|error| self.broken(&error))?;
        match value {
            Value::Null => Ok(SettingsRecord::default()),
            Value::Mapping(settings) => {
                self.refuse_unknown(&settings)?;
                serde_norway::from_value(Value::Mapping(settings))
                    .map_err(|error| self.broken(&error))
            }
            Value::Bool(_)
            | Value::Number(_)
            | Value::String(_)
            | Value::Sequence(_)
            | Value::Tagged(_) => Err(SettingsError::Broken {
                file: self.file.to_path_buf(),
                place: self.places.first_line(),
                reason: "a setting is needed, its name, a colon and its value".to_owned(),
            }),
        }
    }

    fn refuse_unknown(self, settings: &Mapping) -> Result<(), SettingsError> {
        let known = |key: &Value| {
            SettingNameEnum::ALL
                .iter()
                .any(|setting| key.as_str() == Some(setting.name()))
        };
        let Some(key) = settings.keys().find(|key| !known(key)) else {
            return Ok(());
        };
        let name = key.as_str().map_or_else(
            || serde_norway::to_string(key).unwrap_or_default(),
            str::to_owned,
        );
        let name = name.trim().to_owned();
        Err(SettingsError::Unknown {
            file: self.file.to_path_buf(),
            place: self.places.name(&name),
            name,
        })
    }

    fn broken(self, error: &Error) -> SettingsError {
        let text = error.to_string();
        let reason = text.split(" at line ").next().unwrap_or(&text);
        SettingsError::Broken {
            file: self.file.to_path_buf(),
            place: error.location().map_or_else(
                || self.places.first_line(),
                |place| self.places.position(place.line(), place.column()),
            ),
            reason: format!("not valid YAML: {reason}"),
        }
    }

    fn read<T>(
        self,
        value: Option<Value>,
        setting: SettingNameEnum,
        convert: impl Fn(&Value) -> Option<T>,
    ) -> Result<Option<T>, SettingsError> {
        let Some(value) = value else {
            return Ok(None);
        };
        convert(&value)
            .map(Some)
            .ok_or_else(|| SettingsError::Wrong {
                file: self.file.to_path_buf(),
                place: self.places.value(setting.name()),
                setting,
            })
    }

    fn path(self, value: &Value) -> Option<PathBuf> {
        let text = value.as_str()?;
        let path = text
            .strip_prefix(HOME_MARK)
            .map_or_else(|| PathBuf::from(text), |inner| self.home.join(inner));
        path.is_absolute().then_some(path)
    }
}

#[cfg(test)]
#[path = "settings_text_to_domain_mapper_test.rs"]
mod settings_text_to_domain_mapper_test;
