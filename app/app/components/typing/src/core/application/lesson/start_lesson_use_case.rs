//! Gives the user a lesson.

use std::sync::{Arc, Mutex, PoisonError};

use crate::core::application::random_service::RandomService;
use crate::core::application::start_test_error::StartTestError;
use crate::core::domain::ladder::ladder_text_domain_service::LadderTextDomainService;
use crate::core::domain::layout::layout_enum::LayoutEnum;
use crate::core::domain::lesson::lesson_choice_enum::LessonChoiceEnum;
use crate::core::domain::lesson::lesson_start_domain_service::LessonStartDomainService;
use crate::core::domain::practice::practice_catalogue_value_object::PracticeCatalogueValueObject;
use crate::core::domain::practice::practice_kind_enum::PracticeKindEnum;
use crate::core::domain::test_history_aggregate_root::TestHistoryAggregateRoot;
use crate::core::domain::test_length_value_object::TestLengthValueObject;
use crate::core::domain::typing_test_entity::TypingTestEntity;

/// Finds what the lesson trains and writes its first lines.
#[derive(Debug)]
pub(crate) struct StartLessonUseCase {
    catalogue: Arc<PracticeCatalogueValueObject>,
    history: Arc<Mutex<TestHistoryAggregateRoot>>,
    random: Arc<dyn RandomService>,
}

impl StartLessonUseCase {
    pub(crate) fn new(
        catalogue: &Arc<PracticeCatalogueValueObject>,
        history: &Arc<Mutex<TestHistoryAggregateRoot>>,
        random: &Arc<dyn RandomService>,
    ) -> Self {
        Self {
            catalogue: Arc::clone(catalogue),
            history: Arc::clone(history),
            random: Arc::clone(random),
        }
    }

    pub(crate) fn execute(
        &self,
        kind: PracticeKindEnum,
        choice: LessonChoiceEnum,
        capitals: bool,
        layout: LayoutEnum,
    ) -> Result<TypingTestEntity, StartTestError> {
        let (id, mut order) = self.random.new_test()?;
        let lessons = LessonStartDomainService::new(&self.catalogue, layout);
        let start = lessons.start(kind, choice, capitals, &mut order)?;
        let mut history = self.history.lock().unwrap_or_else(PoisonError::into_inner);
        let steps =
            LadderTextDomainService::begin(&self.catalogue, history.spots(), start, &mut order);
        let test = TypingTestEntity::by_steps(id, TestLengthValueObject::of_lesson(), steps);
        history.offer(test.clone());
        Ok(test)
    }
}

#[cfg(test)]
#[path = "start_lesson_use_case_test.rs"]
mod start_lesson_use_case_test;
