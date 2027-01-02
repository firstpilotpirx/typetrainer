//! The failed update: a small JSON file beside the installed program.

use std::io::{self, ErrorKind};
use std::path::PathBuf;

use super::failed_update_record::FailedUpdateRecord;
use crate::core::application::failed_update_repository::FailedUpdateRepository;
use crate::core::application::permanent_run_error::PermanentRunError;
use crate::core::domain::failed_update_value_object::FailedUpdateValueObject;

/// Keeps the failed update in one file.
#[derive(Debug)]
pub(crate) struct FilesystemFailedUpdateRepository {
    file: PathBuf,
}

impl FilesystemFailedUpdateRepository {
    pub(crate) const fn new(file: PathBuf) -> Self {
        Self { file }
    }

    fn refused(&self, error: &io::Error) -> PermanentRunError {
        PermanentRunError::Refused(format!("{} cannot be used: {error}", self.file.display()))
    }

    fn read(&self) -> io::Result<FailedUpdateValueObject> {
        let text = std::fs::read(&self.file)?;
        serde_json::from_slice::<FailedUpdateRecord>(&text)?
            .try_into()
            .map_err(io::Error::other)
    }

    fn write(&self, failed: &FailedUpdateValueObject) -> io::Result<()> {
        if let Some(folder) = self.file.parent() {
            std::fs::create_dir_all(folder)?;
        }
        std::fs::write(
            &self.file,
            serde_json::to_string(&FailedUpdateRecord::from(failed))?,
        )
    }
}

impl FailedUpdateRepository for FilesystemFailedUpdateRepository {
    fn find(&self) -> Result<Option<FailedUpdateValueObject>, PermanentRunError> {
        match self.read() {
            Ok(failed) => Ok(Some(failed)),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(error) => Err(self.refused(&error)),
        }
    }

    fn save(&self, failed: &FailedUpdateValueObject) -> Result<(), PermanentRunError> {
        self.write(failed).map_err(|error| self.refused(&error))
    }

    fn delete(&self) -> Result<(), PermanentRunError> {
        match std::fs::remove_file(&self.file) {
            Err(error) if error.kind() != ErrorKind::NotFound => Err(self.refused(&error)),
            Ok(()) | Err(_) => Ok(()),
        }
    }
}

#[cfg(test)]
#[path = "filesystem_failed_update_repository_test.rs"]
mod filesystem_failed_update_repository_test;
