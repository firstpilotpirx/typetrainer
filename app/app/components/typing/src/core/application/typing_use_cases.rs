//! Everything the user can do with typing tests.

use std::sync::{Arc, Mutex};

use super::finish_test_use_case::FinishTestUseCase;
use super::journal_repository::JournalRepository;
use super::random_service::RandomService;
use super::record_keys_use_case::RecordKeysUseCase;
use super::show_mistakes_use_case::ShowMistakesUseCase;
use super::show_practice_use_case::ShowPracticeUseCase;
use super::show_results_use_case::ShowResultsUseCase;
use super::show_test_weak_spots_use_case::ShowTestWeakSpotsUseCase;
use super::show_weak_spots_use_case::ShowWeakSpotsUseCase;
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
    pub(crate) mistakes: ShowMistakesUseCase,
    pub(crate) weak_spots: ShowWeakSpotsUseCase,
    pub(crate) test_weak_spots: ShowTestWeakSpotsUseCase,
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
            finish: FinishTestUseCase::new(Arc::clone(&history), Arc::clone(&journal)),
            show: ShowResultsUseCase::new(Arc::clone(&history)),
            practice: ShowPracticeUseCase::new(Arc::clone(&catalogue)),
            mistakes: ShowMistakesUseCase::new(catalogue, Arc::clone(&history)),
            weak_spots: ShowWeakSpotsUseCase::new(Arc::clone(&history)),
            test_weak_spots: ShowTestWeakSpotsUseCase::new(history, journal),
        }
    }
}

#[cfg(test)]
#[path = "typing_use_cases_test.rs"]
mod typing_use_cases_test;
