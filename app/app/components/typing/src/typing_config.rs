//! Wiring of the component: its adapters behind its ports.

use std::path::PathBuf;
use std::sync::Arc;

use axum::Router;
use utoipa::{OpenApi as _, openapi::OpenApi};

use crate::adapters::primary::statistics::cli::stats_command::StatsCommand;
use crate::adapters::primary::typingtest::http::axum_config;
use crate::adapters::primary::typingtest::http::openapi_config::OpenapiConfig;
use crate::adapters::secondary::calendar::os::os_today_service::OsTodayService;
use crate::adapters::secondary::journal::filesystem::filesystem_journal_repository::FilesystemJournalRepository;
use crate::adapters::secondary::pagesettings::filesystem::filesystem_page_settings_repository::FilesystemPageSettingsRepository;
use crate::adapters::secondary::randomness::os::os_random_service::OsRandomService;
use crate::adapters::secondary::wordlist::embedded::embedded_word_list_repository::EmbeddedWordListRepository;
use crate::adapters::secondary::wordlist::filesystem::filesystem_word_list_repository::FilesystemWordListRepository;
use crate::core::application::journal_repository::JournalRepository;
use crate::core::application::start_typing_error::StartTypingError;
use crate::core::application::statistics_use_cases::StatisticsUseCases;
use crate::core::application::today_service::TodayService;
use crate::core::application::typing_ports::TypingPorts;
use crate::core::application::typing_use_cases::TypingUseCases;
use crate::core::application::word_list_repository::WordListRepository;
use crate::core::domain::test_history_aggregate_root::TestHistoryAggregateRoot;

pub use crate::adapters::primary::statistics::cli::stats_request::StatsRequest;

/// Builds the component for the program.
#[derive(Debug)]
pub struct TypingConfig {
    /// The user's own word list; without it the built-in words are used.
    pub words_file: Option<PathBuf>,
    /// Where the record of the typed tests and the choices made on the page are.
    pub journal_folder: PathBuf,
}

impl TypingConfig {
    /// The calls of the component on the real computer.
    ///
    /// # Errors
    ///
    /// Fails when the word list or the journal cannot be used.
    pub async fn build(self) -> Result<Router, StartTypingError> {
        Self::connect(TypingPorts {
            words: word_list(self.words_file),
            page_settings: Arc::new(FilesystemPageSettingsRepository::new(&self.journal_folder)),
            journal: Arc::new(FilesystemJournalRepository::new(self.journal_folder)),
            random: Arc::new(OsRandomService),
            today: Arc::new(OsTodayService),
        })
        .await
    }

    /// The command that prints statistics; it makes and changes no file.
    ///
    /// # Errors
    ///
    /// Fails when the word list cannot be used.
    pub async fn stats_command(self) -> Result<StatsCommand, StartTypingError> {
        let list = word_list(self.words_file).load().await?;
        let journal: Arc<dyn JournalRepository> =
            Arc::new(FilesystemJournalRepository::new(self.journal_folder));
        let today: Arc<dyn TodayService> = Arc::new(OsTodayService);
        let statistics = StatisticsUseCases::new(&list, &journal, &today);
        Ok(StatsCommand::new(statistics))
    }

    /// The calls of the component behind the given ports.
    ///
    /// # Errors
    ///
    /// Fails when the word list or the journal cannot be used.
    pub async fn connect(ports: TypingPorts) -> Result<Router, StartTypingError> {
        let list = ports.words.load().await?;
        let mut history = TestHistoryAggregateRoot::new(&list);
        ports.journal.replay(&mut |record| history.apply(record))?;
        let cases = TypingUseCases::new(list, history, ports);
        Ok(axum_config::routes(Arc::new(cases)))
    }

    /// The description of the calls.
    #[must_use]
    pub fn api() -> OpenApi {
        OpenapiConfig::openapi()
    }
}

/// The words of the user's file, or the built-in ones without a file.
fn word_list(file: Option<PathBuf>) -> Arc<dyn WordListRepository> {
    match file {
        Some(file) => Arc::new(FilesystemWordListRepository::new(file)),
        None => Arc::new(EmbeddedWordListRepository),
    }
}

#[cfg(test)]
#[path = "typing_config_test.rs"]
mod typing_config_test;
