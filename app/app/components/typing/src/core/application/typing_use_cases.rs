//! Everything the user can do with typing tests.

use std::sync::{Arc, Mutex};

use super::finish_test_use_case::FinishTestUseCase;
use super::journal_repository::JournalRepository;
use super::random_service::RandomService;
use super::record_keys_use_case::RecordKeysUseCase;
use super::show_practice_use_case::ShowPracticeUseCase;
use super::show_results_use_case::ShowResultsUseCase;
use super::start_test_use_case::StartTestUseCase;
use crate::core::domain::practice::practice_catalogue_value_object::PracticeCatalogueValueObject;
use crate::core::domain::test_history_aggregate_root::TestHistoryAggregateRoot;
use crate::core::domain::word_list_value_object::WordListValueObject;

/// The use cases of the component around one shared history.
#[derive(Debug)]
pub(crate) struct TypingUseCases {
    pub(crate) start: StartTestUseCase,
    pub(crate) record: RecordKeysUseCase,
    pub(crate) finish: FinishTestUseCase,
    pub(crate) show: ShowResultsUseCase,
    pub(crate) practice: ShowPracticeUseCase,
}

impl TypingUseCases {
    pub(crate) fn new(
        list: WordListValueObject,
        history: TestHistoryAggregateRoot,
        journal: Arc<dyn JournalRepository>,
        random: Arc<dyn RandomService>,
    ) -> Self {
        let history = Arc::new(Mutex::new(history));
        let catalogue = Arc::new(PracticeCatalogueValueObject::from_list(&list));
        Self {
            start: StartTestUseCase::new(
                list,
                Arc::clone(&catalogue),
                Arc::clone(&history),
                random,
            ),
            record: RecordKeysUseCase::new(Arc::clone(&history), Arc::clone(&journal)),
            finish: FinishTestUseCase::new(Arc::clone(&history), journal),
            show: ShowResultsUseCase::new(history),
            practice: ShowPracticeUseCase::new(catalogue),
        }
    }
}

#[cfg(test)]
#[path = "typing_use_cases_test.rs"]
mod typing_use_cases_test;
