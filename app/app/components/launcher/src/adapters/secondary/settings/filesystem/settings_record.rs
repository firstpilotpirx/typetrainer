//! The settings file as it is written.

use serde::Deserialize;
use serde_norway::Value;

/// Every setting of the file, its value not judged yet; a setting left out or empty is `None`.
#[derive(Debug, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct SettingsRecord {
    pub(super) port: Option<Value>,
    pub(super) network: Option<Value>,
    pub(super) journal_folder: Option<Value>,
    pub(super) words_file: Option<Value>,
}

#[cfg(test)]
#[path = "settings_record_test.rs"]
mod settings_record_test;
