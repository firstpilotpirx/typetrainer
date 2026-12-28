//! What the user may set.

use std::path::{Path, PathBuf};

use super::port_value_object::PortValueObject;

const JOURNAL_FOLDER: &str = ".local/share/typetrainer";

/// The settings of one start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrainerSettingsValueObject {
    pub(crate) port: PortValueObject,
    pub(crate) network: bool,
    pub(crate) journal_folder: PathBuf,
    pub(crate) words_file: Option<PathBuf>,
}

impl TrainerSettingsValueObject {
    /// The settings of a user who set nothing.
    #[must_use]
    pub fn defaults(home: &Path) -> Self {
        Self {
            port: PortValueObject::DEFAULT,
            network: false,
            journal_folder: home.join(JOURNAL_FOLDER),
            words_file: None,
        }
    }

    /// The port of the page.
    #[must_use]
    pub const fn port(&self) -> u16 {
        self.port.number()
    }

    /// Whether other devices of the local network may open the page.
    #[must_use]
    pub const fn network(&self) -> bool {
        self.network
    }

    /// The folder of the journal.
    #[must_use]
    pub fn journal_folder(&self) -> &Path {
        &self.journal_folder
    }

    /// The user's own word list; the built-in one when not set.
    #[must_use]
    pub fn words_file(&self) -> Option<&Path> {
        self.words_file.as_deref()
    }
}

#[cfg(test)]
#[path = "trainer_settings_value_object_test.rs"]
mod trainer_settings_value_object_test;
