//! What the trainer printed: a file the system writes.

use std::path::{Path, PathBuf};

use crate::core::application::permanent_run_error::PermanentRunError;
use crate::core::application::run_log_repository::RunLogRepository;
use crate::core::domain::trainer_name::RUNNING;

/// A start that fails again and again repeats its lines, so few are enough.
const MOST_LINES: usize = 5;

/// Reads the file the system writes the output to.
#[derive(Debug)]
pub(crate) struct FilesystemRunLogRepository {
    file: PathBuf,
}

impl FilesystemRunLogRepository {
    pub(crate) const fn new(file: PathBuf) -> Self {
        Self { file }
    }

    /// Where the output goes.
    pub(crate) fn file(&self) -> &Path {
        &self.file
    }

    /// The text so far; a file that is missing holds none.
    fn text(&self) -> String {
        std::fs::read(&self.file).map_or_else(
            |_| String::new(),
            |bytes| String::from_utf8_lossy(&bytes).into_owned(),
        )
    }
}

impl RunLogRepository for FilesystemRunLogRepository {
    fn last_lines(&self) -> Vec<String> {
        last_lines(&self.text())
    }

    fn port(&self) -> Option<u16> {
        port(&self.text())
    }

    fn empty(&self) -> Result<(), PermanentRunError> {
        let folder = self.file.parent().map_or(Ok(()), std::fs::create_dir_all);
        folder
            .and_then(|()| std::fs::write(&self.file, ""))
            .map_err(|error| {
                let file = self.file.display();
                PermanentRunError::Refused(format!("{file} cannot be written: {error}"))
            })
    }
}

/// The last lines, a repeated one only once.
fn last_lines(text: &str) -> Vec<String> {
    let mut lines: Vec<&str> = Vec::new();
    for line in text.lines().rev() {
        if lines.len() < MOST_LINES && !line.is_empty() && !lines.contains(&line) {
            lines.push(line);
        }
    }
    lines.into_iter().rev().map(str::to_owned).collect()
}

/// The port in the link of the last start that worked.
fn port(text: &str) -> Option<u16> {
    let started = text.lines().rev().find(|line| line.contains(RUNNING))?;
    started.rsplit_once(':')?.1.parse().ok()
}

#[cfg(test)]
#[path = "filesystem_run_log_repository_test.rs"]
mod filesystem_run_log_repository_test;
