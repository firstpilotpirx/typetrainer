//! The choices made on the page: a small YAML file beside the journal.

use std::fs::{OpenOptions, Permissions};
use std::io::{self, ErrorKind, Write as _};
use std::os::unix::fs::{OpenOptionsExt as _, PermissionsExt as _};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use super::page_settings_record::PageSettingsRecord;
use crate::core::application::page_settings_error::PageSettingsError;
use crate::core::application::page_settings_repository::PageSettingsRepository;
use crate::core::domain::page_settings_change_value_object::PageSettingsChangeValueObject;
use crate::core::domain::page_settings_value_object::PageSettingsValueObject;

const FILE_NAME: &str = "page-settings.yaml";
/// The new text is written here first, so a stop in the middle leaves the old file whole.
const NEW_FILE_NAME: &str = "page-settings.yaml.new";
/// Only the user reads the file.
const FILE_RIGHTS: u32 = 0o600;

/// Keeps the choices in a file of the journal's folder.
#[derive(Debug)]
pub(crate) struct FilesystemPageSettingsRepository {
    file: PathBuf,
    new_file: PathBuf,
    /// Lets one change at a time read the file and write the new one.
    writing: Mutex<()>,
}

impl FilesystemPageSettingsRepository {
    pub(crate) fn new(folder: &Path) -> Self {
        Self {
            file: folder.join(FILE_NAME),
            new_file: folder.join(NEW_FILE_NAME),
            writing: Mutex::new(()),
        }
    }

    fn read(&self) -> io::Result<PageSettingsRecord> {
        let text = std::fs::read(&self.file)?;
        serde_norway::from_slice(&text).map_err(io::Error::other)
    }

    fn write(&self, record: &PageSettingsRecord) -> io::Result<()> {
        let text = serde_norway::to_string(record).map_err(io::Error::other)?;
        let mut file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(FILE_RIGHTS)
            .open(&self.new_file)?;
        file.set_permissions(Permissions::from_mode(FILE_RIGHTS))?;
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        std::fs::rename(&self.new_file, &self.file)
    }

    /// Takes a new file that did not get its place away.
    fn clean_up(&self) {
        if let Err(error) = std::fs::remove_file(&self.new_file)
            && error.kind() != ErrorKind::NotFound
        {
            log::warn!("{} is left over: {error}", self.new_file.display());
        }
    }
}

impl PageSettingsRepository for FilesystemPageSettingsRepository {
    fn load(&self) -> PageSettingsValueObject {
        match self.read() {
            Ok(record) => record.into(),
            Err(error) => {
                if error.kind() != ErrorKind::NotFound {
                    log::warn!(
                        "{} cannot be read and is skipped: {error}",
                        self.file.display()
                    );
                }
                PageSettingsValueObject::default()
            }
        }
    }

    fn change(&self, change: PageSettingsChangeValueObject) -> Result<(), PageSettingsError> {
        let _one_at_a_time = self.writing.lock().unwrap_or_else(PoisonError::into_inner);
        let settings = change.apply_to(self.load());
        self.write(&settings.into()).map_err(|error| {
            self.clean_up();
            PageSettingsError {
                file: self.file.display().to_string(),
                reason: error.to_string(),
            }
        })
    }
}

#[cfg(test)]
#[path = "filesystem_page_settings_repository_test.rs"]
mod filesystem_page_settings_repository_test;
