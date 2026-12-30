//! A journal in memory.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use typing::{JournalError, JournalRecordEnum, JournalRepository};

/// Holds the recorded facts, the oldest first; while it is closed it takes and shows none.
#[derive(Debug, Default)]
pub(crate) struct FakeJournalRepository {
    pub(crate) records: Mutex<Vec<JournalRecordEnum>>,
    pub(crate) closed: AtomicBool,
}

impl FakeJournalRepository {
    fn check_open(&self) -> Result<(), JournalError> {
        if self.closed.load(Ordering::Relaxed) {
            return Err(JournalError {
                folder: "fake".to_owned(),
                reason: "closed".to_owned(),
            });
        }
        Ok(())
    }
}

impl JournalRepository for FakeJournalRepository {
    fn replay(&self, show: &mut dyn FnMut(JournalRecordEnum)) -> Result<(), JournalError> {
        self.check_open()?;
        self.records.lock().unwrap().iter().cloned().for_each(show);
        Ok(())
    }

    fn read(&self, show: &mut dyn FnMut(JournalRecordEnum)) -> Result<(), JournalError> {
        self.replay(show)
    }

    fn append(&self, records: &[JournalRecordEnum]) -> Result<(), JournalError> {
        self.check_open()?;
        self.records.lock().unwrap().extend_from_slice(records);
        Ok(())
    }
}
