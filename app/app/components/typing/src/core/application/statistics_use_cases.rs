//! Every question about a period.

use std::sync::Arc;

use super::journal_repository::JournalRepository;
use super::show_statistics_use_case::ShowStatisticsUseCase;
use super::show_test_list_use_case::ShowTestListUseCase;
use super::show_weak_progress_use_case::ShowWeakProgressUseCase;
use super::statistics_ports::StatisticsPorts;
use super::today_service::TodayService;
use crate::core::domain::weakspot::vocabulary_value_object::VocabularyValueObject;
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
        let ports = StatisticsPorts {
            journal: Arc::clone(journal),
            today: Arc::clone(today),
        };
        let vocabulary = Arc::new(VocabularyValueObject::from_list(list));
        Self {
            typing: ShowStatisticsUseCase::new(Arc::clone(&vocabulary), ports.clone()),
            weak: ShowWeakProgressUseCase::new(vocabulary, ports.clone()),
            tests: ShowTestListUseCase::new(ports),
        }
    }
}

#[cfg(test)]
#[path = "statistics_use_cases_test.rs"]
mod statistics_use_cases_test;
