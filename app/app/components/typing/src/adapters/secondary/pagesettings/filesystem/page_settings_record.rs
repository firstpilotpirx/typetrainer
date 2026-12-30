//! The choices made on the page, as they are written.

use serde::{Deserialize, Serialize};

use crate::core::domain::page_settings_value_object::PageSettingsValueObject;

/// Every choice of the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct PageSettingsRecord {
    enter_at_line_end: bool,
}

impl From<PageSettingsValueObject> for PageSettingsRecord {
    fn from(settings: PageSettingsValueObject) -> Self {
        Self {
            enter_at_line_end: settings.enter_at_line_end,
        }
    }
}

impl From<PageSettingsRecord> for PageSettingsValueObject {
    fn from(record: PageSettingsRecord) -> Self {
        Self {
            enter_at_line_end: record.enter_at_line_end,
        }
    }
}

#[cfg(test)]
#[path = "page_settings_record_test.rs"]
mod page_settings_record_test;
