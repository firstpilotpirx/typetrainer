//! Gives the user practice of mistakes by steps.

use std::sync::{Arc, Mutex, PoisonError};

use crate::core::application::random_service::RandomService;
use crate::core::application::start_test_error::StartTestError;
use crate::core::domain::ladder::ladder_choice_enum::LadderChoiceEnum;
use crate::core::domain::ladder::ladder_pick_policy::LadderPickPolicy;
use crate::core::domain::ladder::ladder_start_value_object::LadderStartValueObject;
use crate::core::domain::ladder::ladder_text_domain_service::LadderTextDomainService;
use crate::core::domain::layout::layout_enum::LayoutEnum;
use crate::core::domain::practice::practice_catalogue_value_object::PracticeCatalogueValueObject;
use crate::core::domain::test_history_aggregate_root::TestHistoryAggregateRoot;
use crate::core::domain::test_length_value_object::TestLengthValueObject;
use crate::core::domain::typing_test_entity::TypingTestEntity;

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
        layout: LayoutEnum,
    ) -> Result<TypingTestEntity, StartTestError> {
        let (id, mut order) = self.random.new_test()?;
        let mut history = self.history.lock().unwrap_or_else(PoisonError::into_inner);
        let steps = LadderStartValueObject {
            spots: LadderPickPolicy::choose(&self.catalogue, history.spots(), choice)?,
            lines: Vec::new(),
            lesson: None,
            layout: None,
        };
        let steps = steps.in_layout(Some(layout));
        let steps =
            LadderTextDomainService::begin(&self.catalogue, history.spots(), steps, &mut order);
        let test = TypingTestEntity::by_steps(id, length, steps);
        history.offer(test.clone());
        Ok(test)
    }
}

#[cfg(test)]
#[path = "start_ladder_use_case_test.rs"]
mod start_ladder_use_case_test;
