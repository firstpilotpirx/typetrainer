//! The journal: a text file that only grows.

use std::fs::{DirBuilder, File, OpenOptions, Permissions};
use std::io::{self, BufRead as _, BufReader, Read as _, Seek as _, SeekFrom, Write as _};
use std::os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _, PermissionsExt as _};
use std::path::PathBuf;

use super::journal_line_record::JournalLineRecord;
use super::journal_line_to_domain_mapper::JournalLineToDomainMapper;
use crate::core::application::journal_error::JournalError;
use crate::core::application::journal_repository::JournalRepository;
use crate::core::domain::journal_record_enum::JournalRecordEnum;

const FILE_NAME: &str = "journal.jsonl";
const LINE_BREAK: u8 = b'\n';
/// Only the user enters the folder and reads the file.
const FOLDER_RIGHTS: u32 = 0o700;
const FILE_RIGHTS: u32 = 0o600;

/// Keeps one line per fact in the journal file of a folder.
#[derive(Debug)]
pub(crate) struct FilesystemJournalRepository {
    folder: PathBuf,
}

impl FilesystemJournalRepository {
    pub(crate) fn new(folder: PathBuf) -> Self {
        Self { folder }
    }

    /// The journal file, made when it is missing; it can be read and only be added to.
    fn open(&self) -> io::Result<File> {
        OpenOptions::new()
            .read(true)
            .append(true)
            .create(true)
            .mode(FILE_RIGHTS)
            .open(self.folder.join(FILE_NAME))
    }

    /// Makes the folder when it is missing and closes the file to other users.
    fn prepare(&self) -> io::Result<File> {
        DirBuilder::new()
            .recursive(true)
            .mode(FOLDER_RIGHTS)
            .create(&self.folder)?;
        let file = self.open()?;
        file.set_permissions(Permissions::from_mode(FILE_RIGHTS))?;
        Ok(file)
    }

    /// Writes the lines in one go. A write that fails half way, as on a full disk, can leave some
    /// whole lines; the page sends them again, and the history skips the ones it knows by `seq`.
    fn write(&self, records: &[JournalRecordEnum]) -> io::Result<()> {
        let mut file = self.open()?;
        let mut text = Vec::new();
        if !ends_with_a_line_break(&mut file)? {
            text.push(LINE_BREAK);
        }
        for record in records {
            serde_json::to_writer(&mut text, &JournalLineToDomainMapper::to_line(record))?;
            text.push(LINE_BREAK);
        }
        file.write_all(&text)
    }

    /// The file as it is; nothing when there is none.
    fn find(&self) -> io::Result<Option<File>> {
        match File::open(self.folder.join(FILE_NAME)) {
            Ok(file) => Ok(Some(file)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
        }
    }

    /// Shows the facts of the file when there is one and counts the lines that cannot be read. No
    /// result is counted from the release of a key, so those lines, half of all, are passed over.
    fn show_found(&self, show: &mut dyn FnMut(JournalRecordEnum)) -> io::Result<usize> {
        match self.find()? {
            Some(file) => show_lines(lines_of(file).filter(is_counted), show),
            None => Ok(0),
        }
    }

    /// Tells what a reading that skipped so many lines came to.
    fn end_reading(&self, skipped: io::Result<usize>) -> Result<(), JournalError> {
        let skipped = skipped.map_err(|error| self.error(&error))?;
        if skipped > 0 {
            log::warn!("{skipped} lines of the journal cannot be read and are skipped");
        }
        Ok(())
    }

    fn error(&self, error: &io::Error) -> JournalError {
        JournalError {
            folder: self.folder.display().to_string(),
            reason: error.to_string(),
        }
    }
}

/// Whether a new line can begin at the end of the file: not after a line that was cut.
fn ends_with_a_line_break(file: &mut File) -> io::Result<bool> {
    if file.metadata()?.len() == 0 {
        return Ok(true);
    }
    let mut last = [0];
    file.seek(SeekFrom::End(-1))?;
    file.read_exact(&mut last)?;
    Ok(last == [LINE_BREAK])
}

/// The lines of the file one after another.
fn lines_of(file: File) -> impl Iterator<Item = io::Result<Vec<u8>>> {
    BufReader::new(file).split(LINE_BREAK)
}

/// Whether a result can be counted from the line; a failed reading stays to be told.
fn is_counted(line: &io::Result<Vec<u8>>) -> bool {
    !matches!(line, Ok(line) if JournalLineRecord::is_release(line))
}

/// Shows the fact of every line that can be read as one and counts the other lines.
fn show_lines(
    lines: impl Iterator<Item = io::Result<Vec<u8>>>,
    show: &mut dyn FnMut(JournalRecordEnum),
) -> io::Result<usize> {
    let mut skipped = 0;
    for line in lines {
        let record = serde_json::from_slice::<JournalLineRecord>(&line?).ok();
        match record.and_then(JournalLineToDomainMapper::to_domain) {
            Some(record) => show(record),
            None => skipped += 1,
        }
    }
    Ok(skipped)
}

impl JournalRepository for FilesystemJournalRepository {
    fn replay(&self, show: &mut dyn FnMut(JournalRecordEnum)) -> Result<(), JournalError> {
        self.end_reading(
            self.prepare()
                .and_then(|file| show_lines(lines_of(file), show)),
        )
    }

    fn read(&self, show: &mut dyn FnMut(JournalRecordEnum)) -> Result<(), JournalError> {
        self.end_reading(self.show_found(show))
    }

    fn append(&self, records: &[JournalRecordEnum]) -> Result<(), JournalError> {
        self.write(records).map_err(|error| self.error(&error))
    }
}

#[cfg(test)]
#[path = "filesystem_journal_repository_test.rs"]
mod filesystem_journal_repository_test;
