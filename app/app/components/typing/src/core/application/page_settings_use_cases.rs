//! Everything the user can do with the choices kept for later starts.

use std::sync::Arc;

use super::change_page_settings_use_case::ChangePageSettingsUseCase;
use super::page_settings_repository::PageSettingsRepository;
use super::show_page_settings_use_case::ShowPageSettingsUseCase;

/// The use cases of the choices made on the page.
#[derive(Debug)]
pub(crate) struct PageSettingsUseCases {
    pub(crate) show: ShowPageSettingsUseCase,
    pub(crate) change: ChangePageSettingsUseCase,
}

impl PageSettingsUseCases {
    pub(crate) fn new(settings: Arc<dyn PageSettingsRepository>) -> Self {
        Self {
            show: ShowPageSettingsUseCase::new(Arc::clone(&settings)),
            change: ChangePageSettingsUseCase::new(settings),
        }
    }
}

#[cfg(test)]
#[path = "page_settings_use_cases_test.rs"]
mod page_settings_use_cases_test;
