//! Where a trainer keeps its files.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::Ordering;

use tempfile::TempDir;

use super::fake_journal_repository::FakeJournalRepository;
use super::fake_page_settings_repository::FakePageSettingsRepository;
use super::fake_today_service::FakeTodayService;

/// The disk of a scenario, or what stands for it in memory.
#[derive(Debug, Default)]
pub(crate) struct Storage {
    /// The folder of the files of this scenario.
    pub(crate) folder: Option<TempDir>,
    /// How often the words of the list stand in text; a word that is not here counts 1.
    pub(crate) frequencies: BTreeMap<String, u64>,
    /// The journal of a trainer without a disk.
    pub(crate) journal: Arc<FakeJournalRepository>,
    /// The day it is for a trainer without a disk.
    pub(crate) today: Arc<FakeTodayService>,
    /// The choices made on the page of a trainer without a disk.
    pub(crate) page_settings: Arc<FakePageSettingsRepository>,
}

impl Storage {
    /// From now on the journal in memory cannot be used.
    pub(crate) fn close_journal(&self) {
        self.journal.closed.store(true, Ordering::Relaxed);
    }
}
