//! Everything the user can do with typing tests.

use std::sync::{Arc, Mutex};

use super::change_page_settings_use_case::ChangePageSettingsUseCase;
use super::finish_test_use_case::FinishTestUseCase;
use super::ladder_use_cases::LadderUseCases;
use super::lesson_use_cases::LessonUseCases;
use super::record_keys_use_case::RecordKeysUseCase;
use super::show_mistakes_use_case::ShowMistakesUseCase;
use super::show_page_settings_use_case::ShowPageSettingsUseCase;
use super::show_practice_use_case::ShowPracticeUseCase;
use super::show_results_use_case::ShowResultsUseCase;
use super::show_weak_spots_use_case::ShowWeakSpotsUseCase;
use super::start_test_use_case::StartTestUseCase;
use super::statistics_use_cases::StatisticsUseCases;
use super::test_report_use_cases::TestReportUseCases;
use super::typing_ports::TypingPorts;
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
    pub(crate) ladder: LadderUseCases,
    pub(crate) lessons: LessonUseCases,
    pub(crate) weak_spots: ShowWeakSpotsUseCase,
    pub(crate) test_reports: TestReportUseCases,
    pub(crate) statistics: StatisticsUseCases,
    pub(crate) show_page_settings: ShowPageSettingsUseCase,
    pub(crate) change_page_settings: ChangePageSettingsUseCase,
}

impl TypingUseCases {
    /// The use cases for the words and the history the ports gave.
    pub(crate) fn new(
        list: WordListValueObject,
        history: TestHistoryAggregateRoot,
        ports: TypingPorts,
    ) -> Self {
        let TypingPorts {
            words: _,
            journal,
            random,
            page_settings,
            today,
        } = ports;
        let history = Arc::new(Mutex::new(history));
        let catalogue = Arc::new(PracticeCatalogueValueObject::from_list(&list));
        Self {
            ladder: LadderUseCases::new(&catalogue, &history, &journal, &random),
            lessons: LessonUseCases::new(&catalogue, &history, &random),
            statistics: StatisticsUseCases::new(&list, &journal, &today),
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
            test_reports: TestReportUseCases::new(&history, &journal),
            show_page_settings: ShowPageSettingsUseCase::new(Arc::clone(&page_settings)),
            change_page_settings: ChangePageSettingsUseCase::new(page_settings),
        }
    }
}

#[cfg(test)]
#[path = "typing_use_cases_test.rs"]
mod typing_use_cases_test;
