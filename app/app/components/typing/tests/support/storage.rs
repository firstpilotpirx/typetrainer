//! Where a trainer keeps its files.

use std::sync::Arc;

use tempfile::TempDir;

use super::fake_page_settings_repository::FakePageSettingsRepository;

/// The disk of a scenario, or what stands for it in memory.
#[derive(Debug, Default)]
pub(crate) struct Storage {
    /// The folder of the files of this scenario.
    pub(crate) folder: Option<TempDir>,
    /// The choices made on the page of a trainer without a disk.
    pub(crate) page_settings: Arc<FakePageSettingsRepository>,
}
