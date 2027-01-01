//! Every question about a period.

use std::sync::Arc;

use super::journal_repository::JournalRepository;
use super::show_statistics_use_case::ShowStatisticsUseCase;
use super::show_test_list_use_case::ShowTestListUseCase;
use super::show_weak_progress_use_case::ShowWeakProgressUseCase;
use super::today_service::TodayService;
use crate::core::domain::word_list_value_object::WordListValueObject;

/// The use cases behind the three views of the statistics.
#[derive(Debug)]
pub(crate) struct StatisticsUseCases {
    pub(crate) typing: ShowStatisticsUseCase,
    pub(crate) weak: ShowWeakProgressUseCase,
    pub(crate) tests: ShowTestListUseCase,
}

impl StatisticsUseCases {
    pub(crate) fn new(
        list: &WordListValueObject,
        journal: &Arc<dyn JournalRepository>,
        today: &Arc<dyn TodayService>,
    ) -> Self {
        Self {
            typing: ShowStatisticsUseCase::new(list, Arc::clone(journal), Arc::clone(today)),
            weak: ShowWeakProgressUseCase::new(list, Arc::clone(journal), Arc::clone(today)),
            tests: ShowTestListUseCase::new(Arc::clone(journal), Arc::clone(today)),
        }
    }
}

#[cfg(test)]
#[path = "statistics_use_cases_test.rs"]
mod statistics_use_cases_test;
