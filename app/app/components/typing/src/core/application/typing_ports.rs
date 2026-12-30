//! Everything the typing tests need from outside.

use std::sync::Arc;

use super::journal_repository::JournalRepository;
use super::page_settings_repository::PageSettingsRepository;
use super::random_service::RandomService;
use super::today_service::TodayService;
use super::word_list_repository::WordListRepository;

/// The ports of the component, one of each.
#[derive(Debug, Clone)]
pub struct TypingPorts {
    pub words: Arc<dyn WordListRepository>,
    pub journal: Arc<dyn JournalRepository>,
    pub random: Arc<dyn RandomService>,
    pub page_settings: Arc<dyn PageSettingsRepository>,
    pub today: Arc<dyn TodayService>,
}

#[cfg(test)]
#[path = "typing_ports_test.rs"]
mod typing_ports_test;
