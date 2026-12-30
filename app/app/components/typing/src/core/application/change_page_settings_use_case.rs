//! Keeps a choice made on the page.

use std::sync::Arc;

use super::page_settings_error::PageSettingsError;
use super::page_settings_repository::PageSettingsRepository;
use crate::core::domain::page_settings_value_object::PageSettingsValueObject;

/// Replaces the kept choices.
#[derive(Debug)]
pub(crate) struct ChangePageSettingsUseCase {
    settings: Arc<dyn PageSettingsRepository>,
}

impl ChangePageSettingsUseCase {
    pub(crate) fn new(settings: Arc<dyn PageSettingsRepository>) -> Self {
        Self { settings }
    }

    /// Keeps the choices for the next tests and starts.
    pub(crate) fn execute(
        &self,
        settings: PageSettingsValueObject,
    ) -> Result<(), PageSettingsError> {
        self.settings.save(settings)
    }
}

#[cfg(test)]
#[path = "change_page_settings_use_case_test.rs"]
mod change_page_settings_use_case_test;
