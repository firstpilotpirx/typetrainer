//! The choices made on the page, in memory.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use typing::{PageSettingsError, PageSettingsRepository, PageSettingsValueObject};

/// Holds the last choice; while it is closed it takes none.
#[derive(Debug, Default)]
pub(crate) struct FakePageSettingsRepository {
    pub(crate) kept: Mutex<Option<PageSettingsValueObject>>,
    pub(crate) closed: AtomicBool,
}

impl PageSettingsRepository for FakePageSettingsRepository {
    fn load(&self) -> PageSettingsValueObject {
        self.kept.lock().unwrap().unwrap_or_default()
    }

    fn save(&self, settings: PageSettingsValueObject) -> Result<(), PageSettingsError> {
        if self.closed.load(Ordering::Relaxed) {
            return Err(PageSettingsError {
                file: "fake".to_owned(),
                reason: "closed".to_owned(),
            });
        }
        *self.kept.lock().unwrap() = Some(settings);
        Ok(())
    }
}
