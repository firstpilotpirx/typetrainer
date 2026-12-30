//! The choices made on the page, in memory.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use typing::{
    PageSettingsChangeValueObject, PageSettingsError, PageSettingsRepository,
    PageSettingsValueObject,
};

/// Holds the last choices; while it is closed it takes none.
#[derive(Debug, Default)]
pub(crate) struct FakePageSettingsRepository {
    pub(crate) kept: Mutex<Option<PageSettingsValueObject>>,
    pub(crate) closed: AtomicBool,
}

impl PageSettingsRepository for FakePageSettingsRepository {
    fn load(&self) -> PageSettingsValueObject {
        self.kept.lock().unwrap().unwrap_or_default()
    }

    fn change(&self, change: PageSettingsChangeValueObject) -> Result<(), PageSettingsError> {
        if self.closed.load(Ordering::Relaxed) {
            return Err(PageSettingsError {
                file: "fake".to_owned(),
                reason: "closed".to_owned(),
            });
        }
        let mut kept = self.kept.lock().unwrap();
        *kept = Some(change.apply_to(kept.unwrap_or_default()));
        Ok(())
    }
}
