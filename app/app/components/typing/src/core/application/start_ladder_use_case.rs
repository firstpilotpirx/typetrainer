//! Gives the user practice of mistakes by steps.

use std::sync::{Arc, Mutex, PoisonError};

use super::random_service::RandomService;
use super::start_test_error::StartTestError;
use crate::core::domain::ladder::ladder_choice_enum::LadderChoiceEnum;
use crate::core::domain::ladder::ladder_course_value_object::LadderCourseValueObject;
use crate::core::domain::ladder::ladder_pick_policy::LadderPickPolicy;
use crate::core::domain::ladder::ladder_start_value_object::LadderStartValueObject;
use crate::core::domain::ladder::ladder_text_domain_service::LadderTextDomainService;
use crate::core::domain::practice::practice_catalogue_value_object::PracticeCatalogueValueObject;
use crate::core::domain::test_history_aggregate_root::TestHistoryAggregateRoot;
use crate::core::domain::test_length_value_object::TestLengthValueObject;
use crate::core::domain::typing_test_entity::TypingTestEntity;

/// The lines the user sees at once.
const FIRST_LINES: usize = 3;

/// Picks the mistakes and writes the first lines.
#[derive(Debug)]
pub(crate) struct StartLadderUseCase {
    catalogue: Arc<PracticeCatalogueValueObject>,
    history: Arc<Mutex<TestHistoryAggregateRoot>>,
    random: Arc<dyn RandomService>,
}

impl StartLadderUseCase {
    pub(crate) fn new(
        catalogue: Arc<PracticeCatalogueValueObject>,
        history: Arc<Mutex<TestHistoryAggregateRoot>>,
        random: Arc<dyn RandomService>,
    ) -> Self {
        Self {
            catalogue,
            history,
            random,
        }
    }

    pub(crate) fn execute(
        &self,
        length: TestLengthValueObject,
        choice: LadderChoiceEnum,
    ) -> Result<TypingTestEntity, StartTestError> {
        let (id, mut order) = self.random.new_test()?;
        let mut history = self.history.lock().unwrap_or_else(PoisonError::into_inner);
        let mut steps = LadderStartValueObject {
            spots: LadderPickPolicy::choose(&self.catalogue, history.spots(), choice)?,
            lines: Vec::new(),
            lesson: None,
        };
        for _ in 0..FIRST_LINES {
            let course = LadderCourseValueObject::after(&steps, &[], length);
            let lesson = steps.lesson.as_ref();
            let text = LadderTextDomainService::new(&self.catalogue, history.spots(), lesson);
            let line = text.next(&course, &mut order);
            steps.lines.extend(line);
        }
        let test = TypingTestEntity::by_steps(id, length, steps);
        history.offer(test.clone());
        Ok(test)
    }
}

#[cfg(test)]
#[path = "start_ladder_use_case_test.rs"]
mod start_ladder_use_case_test;
