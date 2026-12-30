//! Gives the choices made on the page.

use std::sync::Arc;

use super::page_settings_repository::PageSettingsRepository;
use crate::core::domain::page_settings_value_object::PageSettingsValueObject;

/// Looks the kept choices up.
#[derive(Debug)]
pub(crate) struct ShowPageSettingsUseCase {
    settings: Arc<dyn PageSettingsRepository>,
}

impl ShowPageSettingsUseCase {
    pub(crate) fn new(settings: Arc<dyn PageSettingsRepository>) -> Self {
        Self { settings }
    }

    pub(crate) fn execute(&self) -> PageSettingsValueObject {
        self.settings.load()
    }
}

#[cfg(test)]
#[path = "show_page_settings_use_case_test.rs"]
mod show_page_settings_use_case_test;
