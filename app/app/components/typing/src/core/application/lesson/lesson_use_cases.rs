//! Everything the user can do with lessons.

use std::sync::{Arc, Mutex};

use super::show_lessons_use_case::ShowLessonsUseCase;
use super::start_lesson_use_case::StartLessonUseCase;
use crate::core::application::random_service::RandomService;
use crate::core::domain::practice::practice_catalogue_value_object::PracticeCatalogueValueObject;
use crate::core::domain::test_history_aggregate_root::TestHistoryAggregateRoot;

/// The use cases of lessons around the shared history.
#[derive(Debug)]
pub(crate) struct LessonUseCases {
    pub(crate) show: ShowLessonsUseCase,
    pub(crate) start: StartLessonUseCase,
}

impl LessonUseCases {
    pub(crate) fn new(
        catalogue: &Arc<PracticeCatalogueValueObject>,
        history: &Arc<Mutex<TestHistoryAggregateRoot>>,
        random: &Arc<dyn RandomService>,
    ) -> Self {
        Self {
            show: ShowLessonsUseCase::new(Arc::clone(catalogue), Arc::clone(history)),
            start: StartLessonUseCase::new(catalogue, history, random),
        }
    }
}

#[cfg(test)]
#[path = "lesson_use_cases_test.rs"]
mod lesson_use_cases_test;
