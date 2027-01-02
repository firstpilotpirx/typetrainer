//! The program of the permanent run in a folder of its own.

use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use crate::core::application::permanent_run_error::PermanentRunError;
use crate::core::application::service_program_repository::ServiceProgramRepository;

const PROGRAM: &str = "typetrainer";
const PREVIOUS: &str = "typetrainer.previous";
/// The copy is written here first: a program that runs is never changed.
const NEW: &str = "typetrainer.new";

/// Copies a program file into the folder of the permanent run.
#[derive(Debug)]
pub(crate) struct FilesystemServiceProgramRepository {
    source: PathBuf,
    folder: PathBuf,
}

impl FilesystemServiceProgramRepository {
    /// Installs the program `source` in `folder`.
    pub(crate) const fn new(source: PathBuf, folder: PathBuf) -> Self {
        Self { source, folder }
    }

    /// The installed program.
    pub(crate) fn program(&self) -> PathBuf {
        self.folder.join(PROGRAM)
    }

    fn copy(&self) -> io::Result<()> {
        let new = self.folder.join(NEW);
        std::fs::create_dir_all(&self.folder)?;
        std::fs::copy(&self.source, &new)?;
        ignore_missing(std::fs::rename(self.program(), self.folder.join(PREVIOUS)))?;
        std::fs::rename(new, self.program())
    }
}

impl ServiceProgramRepository for FilesystemServiceProgramRepository {
    fn install(&self) -> Result<(), PermanentRunError> {
        self.copy()
            .map_err(|error| refused("the program cannot be installed in", &self.folder, &error))
    }

    fn take_back(&self) -> Result<(), PermanentRunError> {
        std::fs::rename(self.folder.join(PREVIOUS), self.program())
            .map_err(|error| refused("the previous program is not in", &self.folder, &error))
    }

    fn delete(&self) -> Result<(), PermanentRunError> {
        ignore_missing(std::fs::remove_dir_all(&self.folder))
            .map_err(|error| refused("cannot delete", &self.folder, &error))
    }
}

fn ignore_missing(done: io::Result<()>) -> io::Result<()> {
    match done {
        Err(error) if error.kind() != ErrorKind::NotFound => Err(error),
        Ok(()) | Err(_) => Ok(()),
    }
}

fn refused(what: &str, folder: &Path, error: &io::Error) -> PermanentRunError {
    PermanentRunError::Refused(format!("{what} {}: {error}", folder.display()))
}

#[cfg(test)]
#[path = "filesystem_service_program_repository_test.rs"]
mod filesystem_service_program_repository_test;
